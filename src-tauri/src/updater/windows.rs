use super::AvailableUpdate;
use reqwest::{StatusCode, blocking::Client, redirect::Policy};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    fs::File,
    io::{self, Read, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{self, Child, Command},
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0},
    System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW},
};

type UpdateResult<T> = Result<T, Box<dyn std::error::Error>>;

const REPO: &str = "Ntdpz/NZN-Photo-Studio";
const MAX_ASSET: u64 = 256 * 1024 * 1024;
const STAGING: &str = ".nzn-photo-studio-update";
const PORTABLE_EXE: &str = "NZN Photo Studio.exe";
const HELPER: &str = "update-worker.exe";
const BOOT_ENV: &str = "NZN_UPDATE_BOOT";
const ERROR_ENV: &str = "NZN_UPDATE_ERROR";

#[derive(Clone, Copy)]
enum Edition {
    Installer,
    Portable,
}

impl Edition {
    fn detect(exe: &Path) -> Self {
        if exe
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case("nzn-photo-studio.exe"))
            && exe.with_file_name("uninstall.exe").is_file()
        {
            Self::Installer
        } else {
            Self::Portable
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Installer => "Installer",
            Self::Portable => "Portable",
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            Self::Installer => "setup.exe",
            Self::Portable => "portable.zip",
        }
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    state: String,
}

struct Candidate {
    display: AvailableUpdate,
    url: String,
    size: u64,
    digest: String,
}

fn select(
    release: Release,
    current: &Version,
    edition: Edition,
) -> UpdateResult<Option<Candidate>> {
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let version = Version::parse(
        release
            .tag_name
            .strip_prefix('v')
            .ok_or("Invalid release tag.")?,
    )?;
    if !version.pre.is_empty() || version.cmp_precedence(current).is_le() {
        return Ok(None);
    }
    if !version.build.is_empty() {
        return Err("Unexpected build metadata in the release tag.".into());
    }
    let filename = format!(
        "NZN-Photo-Studio-v{version}-windows-x64-{}",
        edition.suffix()
    );
    let asset = release
        .assets
        .into_iter()
        .find(|asset| asset.name == filename && asset.state == "uploaded")
        .ok_or_else(|| format!("The release is missing {filename}."))?;
    let digest = asset
        .digest
        .as_deref()
        .and_then(|digest| digest.strip_prefix("sha256:"))
        .filter(|digest| digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or("GitHub did not provide a valid SHA-256 for the update.")?;
    if !(1..=MAX_ASSET).contains(&asset.size) {
        return Err("The update file has an unexpected size.".into());
    }
    Ok(Some(Candidate {
        url: format!("https://github.com/{REPO}/releases/download/v{version}/{filename}"),
        display: AvailableUpdate {
            version: version.to_string(),
            edition: edition.label(),
            filename,
        },
        size: asset.size,
        digest: digest.to_ascii_lowercase(),
    }))
}

fn client() -> UpdateResult<Client> {
    Ok(Client::builder()
        .user_agent(concat!("NZN-Photo-Studio/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(180))
        .redirect(Policy::custom(|attempt| {
            if attempt.previous().len() < 5
                && attempt.url().scheme() == "https"
                && matches!(
                    attempt.url().host_str(),
                    Some(
                        "github.com"
                            | "release-assets.githubusercontent.com"
                            | "objects.githubusercontent.com"
                    )
                )
            {
                attempt.follow()
            } else {
                attempt.error("Unexpected GitHub download redirect")
            }
        }))
        .build()?)
}

fn latest(client: &Client, edition: Edition) -> UpdateResult<Option<Candidate>> {
    let response = client
        .get(format!(
            "https://api.github.com/repos/{REPO}/releases/latest"
        ))
        .timeout(Duration::from_secs(20))
        .header("Accept", "application/vnd.github+json")
        .send()?;
    if response.status() == StatusCode::NOT_FOUND {
        return Err("No published release is available on GitHub.".into());
    }
    let metadata = response.error_for_status()?.take(1024 * 1024);
    select(
        serde_json::from_reader(metadata)?,
        &Version::parse(env!("CARGO_PKG_VERSION"))?,
        edition,
    )
}

pub(super) fn check() -> Result<Option<AvailableUpdate>, String> {
    (|| -> UpdateResult<_> {
        let exe = env::current_exe()?;
        Ok(latest(&client()?, Edition::detect(&exe))?.map(|candidate| candidate.display))
    })()
    .map_err(|error| format!("Could not check for updates. {error}"))
}

fn verify_download(
    mut source: impl Read,
    destination: &Path,
    candidate: &Candidate,
) -> UpdateResult<()> {
    let mut output = File::create_new(destination)?;
    let mut hash = Sha256::new();
    let mut remaining = candidate.size;
    let mut source = (&mut source).take(candidate.size + 1);
    let mut buffer = [0; 64 * 1024];
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        remaining = remaining
            .checked_sub(count as u64)
            .ok_or("The download exceeded its expected size.")?;
        hash.update(&buffer[..count]);
        output.write_all(&buffer[..count])?;
    }
    let digest: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    if remaining != 0 || digest != candidate.digest {
        return Err("The download failed SHA-256 verification.".into());
    }
    output.sync_all()?;
    Ok(())
}

fn unpack_portable(archive: &Path, destination: &Path) -> UpdateResult<()> {
    let mut archive = zip::ZipArchive::new(File::open(archive)?)?;
    let mut entry = archive.by_name(PORTABLE_EXE)?;
    if !entry.is_file() || entry.is_symlink() || !(1..=MAX_ASSET).contains(&entry.size()) {
        return Err("The Portable ZIP does not contain a valid application file.".into());
    }
    let mut output = File::create_new(destination)?;
    let size = entry.size();
    if io::copy(&mut entry.by_ref().take(size + 1), &mut output)? != size {
        return Err("The Portable ZIP is incomplete.".into());
    }
    output.sync_all()?;
    Ok(())
}

pub(super) fn stage(version: &str) -> Result<(), String> {
    (|| -> UpdateResult<()> {
        let exe = env::current_exe()?;
        let edition = Edition::detect(&exe);
        let client = client()?;
        let candidate = latest(&client, edition)?
            .filter(|candidate| candidate.display.version == version)
            .ok_or("The available version changed. Check for updates again.")?;
        let directory = exe.with_file_name(STAGING);
        fs::create_dir(&directory)
            .map_err(|error| format!("Could not prepare {}. {error}", directory.display()))?;

        if let Err(error) = prepare(&client, &candidate, edition, &exe, &directory) {
            let _ = fs::remove_dir_all(&directory);
            return Err(error);
        }
        Ok(())
    })()
    .map_err(|error| format!("Could not prepare the update. {error}"))
}

fn prepare(
    client: &Client,
    candidate: &Candidate,
    edition: Edition,
    exe: &Path,
    directory: &Path,
) -> UpdateResult<()> {
    let download = directory.join(edition.suffix());
    let response = client.get(&candidate.url).send()?.error_for_status()?;
    verify_download(response, &download, candidate)?;
    if matches!(edition, Edition::Portable) {
        unpack_portable(&download, &directory.join("new.exe"))?;
        fs::remove_file(download)?;
    }

    let helper = directory.join(HELPER);
    fs::copy(exe, &helper)?;
    let mut child = Command::new(helper)
        .arg("--apply-nzn-update")
        .arg(
            exe.file_name()
                .ok_or("The app executable has no filename.")?,
        )
        .arg(process::id().to_string())
        .arg(edition.label())
        .arg(&candidate.display.version)
        .spawn()?;
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if child.try_wait()?.is_some() {
            return Err("The update worker closed before it was ready.".into());
        }
        if directory.join("waiting").is_file() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(50));
    }
    let _ = child.kill();
    let _ = child.wait();
    Err("The update worker did not start.".into())
}

fn wait_for_app(pid: u32, directory: &Path) -> UpdateResult<()> {
    // Open the handle before allowing the app to exit, so PID reuse cannot change what we wait for.
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return Err(io::Error::last_os_error().into());
    }
    let waiting = File::create_new(directory.join("waiting"));
    let result = waiting.map(|_| unsafe { WaitForSingleObject(handle, 30_000) });
    unsafe { CloseHandle(handle) };
    if result? != WAIT_OBJECT_0 {
        return Err("The app did not close. No update was applied.".into());
    }
    Ok(())
}

fn start(exe: &Path, version: &str) -> io::Result<Child> {
    Command::new(exe)
        .env(BOOT_ENV, version)
        .env_remove(ERROR_ENV)
        .spawn()
}

fn await_window(child: &mut Child, directory: &Path) -> UpdateResult<()> {
    let deadline = Instant::now() + Duration::from_secs(45);
    let mut ready_since = None;
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait()? {
            return Err(format!("The new app closed during startup ({status}).").into());
        }
        if directory.join("ready").is_file()
            && ready_since.get_or_insert_with(Instant::now).elapsed() >= Duration::from_secs(2)
        {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("The new app did not open its main window in time.".into())
}

fn apply_portable(exe: &Path, directory: &Path, version: &str) -> UpdateResult<()> {
    let backup = directory.join("previous.exe");
    let pending_backup = directory.join("backup.tmp");
    fs::copy(exe, &pending_backup)?;
    fs::OpenOptions::new()
        .write(true)
        .open(&pending_backup)?
        .sync_all()?;
    fs::rename(pending_backup, &backup)?;
    if let Err(error) = fs::rename(directory.join("new.exe"), exe) {
        fs::remove_file(&backup)?;
        return Err(error.into());
    }

    let result = start(exe, version)
        .map_err(Into::into)
        .and_then(|mut child| {
            let result = await_window(&mut child, directory);
            if result.is_err() && child.try_wait()?.is_none() {
                child.kill()?;
                child.wait()?;
            }
            result
        });
    if let Err(error) = result {
        fs::rename(&backup, exe).map_err(|restore| {
            format!(
                "{error} Could not restore the previous executable. Backup: {}. {restore}",
                backup.display()
            )
        })?;
        return Err(format!("{error} The previous version was restored.").into());
    }

    // The updater has committed. A cleanup failure can leave a backup for manual removal.
    fs::remove_file(backup)?;
    Ok(())
}

fn apply_installer(exe: &Path, parent: &Path, directory: &Path, version: &str) -> UpdateResult<()> {
    // NSIS treats everything after /D= as the literal path, including spaces.
    let mut install_dir = std::ffi::OsString::from("/D=");
    install_dir.push(parent);
    let status = Command::new(directory.join(Edition::Installer.suffix()))
        .args(["/S", "/UPDATE"])
        .raw_arg(install_dir)
        .status()?;
    if !status.success() {
        return Err(format!("The installer exited with {status}.").into());
    }
    start(exe, version)?;
    Ok(())
}

fn apply(args: impl IntoIterator<Item = std::ffi::OsString>) -> UpdateResult<()> {
    let args: Vec<_> = args.into_iter().collect();
    let [filename, pid, edition, version] = args.as_slice() else {
        return Err("Invalid update worker arguments.".into());
    };
    let version = version.to_str().ok_or("Invalid version.")?;
    let helper = env::current_exe()?;
    let directory = helper.parent().ok_or("Missing update directory.")?;
    let parent = directory.parent().ok_or("Missing app directory.")?;
    if helper.file_name() != Some(HELPER.as_ref())
        || directory.file_name() != Some(STAGING.as_ref())
        || !matches!(
            Path::new(filename)
                .components()
                .collect::<Vec<_>>()
                .as_slice(),
            [std::path::Component::Normal(_)]
        )
    {
        return Err("Invalid update worker location.".into());
    }
    let exe = parent.join(filename);
    wait_for_app(
        pid.to_str().ok_or("Invalid app process ID.")?.parse()?,
        directory,
    )?;

    let result = match edition.to_str() {
        Some("Installer") => apply_installer(&exe, parent, directory, version),
        Some("Portable") => apply_portable(&exe, directory, version),
        _ => Err("Invalid update edition.".into()),
    };
    if directory.join("previous.exe").exists() {
        return result;
    }
    File::create_new(directory.join("finished"))?;
    if let Err(error) = result {
        Command::new(&exe)
            .env_remove(BOOT_ENV)
            .env(ERROR_ENV, error.to_string())
            .spawn()
            .map_err(|restart| format!("{error} Could not reopen the app. {restart}"))?;
    }
    Ok(())
}

pub(super) fn run_helper() {
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() != Some("--apply-nzn-update".as_ref()) {
        return;
    }
    if let Err(error) = apply(args) {
        let message: Vec<_> = error.to_string().encode_utf16().chain([0]).collect();
        let title: Vec<_> = "NZN-Frame update".encode_utf16().chain([0]).collect();
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                message.as_ptr(),
                title.as_ptr(),
                MB_ICONERROR,
            )
        };
        process::exit(1);
    }
    process::exit(0);
}

pub(super) fn window_ready() -> Result<Option<String>, String> {
    let boot = env::var(BOOT_ENV).ok();
    let directory = env::current_exe()
        .map_err(|error| error.to_string())?
        .with_file_name(STAGING);
    let confirming =
        boot.as_deref() == Some(env!("CARGO_PKG_VERSION")) && directory.join("waiting").is_file();
    if confirming {
        match File::create_new(directory.join("ready")) {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    if confirming || directory.join("finished").is_file() {
        thread::spawn(move || cleanup(&directory));
    }
    Ok(env::var(ERROR_ENV).ok())
}

fn cleanup(directory: &Path) {
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if directory.join("finished").is_file() {
            // Remove the running helper first. On Windows this can only succeed after it exits.
            let helper = fs::remove_file(directory.join(HELPER));
            if helper.is_ok() || helper.is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
            {
                let _ = fs::remove_dir_all(directory);
                return;
            }
        }
        thread::sleep(Duration::from_millis(250));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(tag: &str) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            assets: [Edition::Installer, Edition::Portable]
                .into_iter()
                .map(|edition| Asset {
                    name: format!("NZN-Photo-Studio-{tag}-windows-x64-{}", edition.suffix()),
                    size: 3,
                    digest: Some(
                        "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
                            .into(),
                    ),
                    state: "uploaded".into(),
                })
                .collect(),
        }
    }

    #[test]
    fn selects_only_a_newer_stable_release_and_the_matching_edition() {
        let current = Version::new(1, 3, 9);
        for edition in [Edition::Installer, Edition::Portable] {
            let update = select(fixture("v1.3.10"), &current, edition)
                .unwrap()
                .unwrap();
            assert_eq!(update.display.version, "1.3.10");
            assert!(update.display.filename.ends_with(edition.suffix()));
            assert!(update.url.ends_with(&update.display.filename));
        }
        for tag in ["v1.3.8", "v1.3.9", "v1.3.9+other", "v1.4.0-beta.1"] {
            assert!(
                select(fixture(tag), &current, Edition::Portable)
                    .unwrap()
                    .is_none()
            );
        }
        let mut release = fixture("v1.4.0");
        release.draft = true;
        assert!(
            select(release, &current, Edition::Portable)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn rejects_missing_assets_and_invalid_digests() {
        let current = Version::new(1, 3, 0);
        let mut release = fixture("v1.4.0");
        release.assets[1].digest = None;
        assert!(select(release, &current, Edition::Portable).is_err());
        let mut release = fixture("v1.4.0");
        release.assets.pop();
        assert!(select(release, &current, Edition::Portable).is_err());
    }

    #[test]
    fn verifies_size_and_sha256() {
        let directory = tempfile::tempdir().unwrap();
        let candidate = select(fixture("v1.4.0"), &Version::new(1, 3, 0), Edition::Portable)
            .unwrap()
            .unwrap();
        verify_download(&b"abc"[..], &directory.path().join("good"), &candidate).unwrap();
        for (index, source) in [b"abd".as_slice(), b"ab", b"abcd"].into_iter().enumerate() {
            assert!(
                verify_download(
                    source,
                    &directory.path().join(index.to_string()),
                    &candidate
                )
                .is_err()
            );
        }
    }

    #[test]
    fn restores_original_bytes_when_portable_cannot_launch() {
        let directory = tempfile::tempdir().unwrap();
        let staging = directory.path().join(STAGING);
        fs::create_dir(&staging).unwrap();
        let exe = directory.path().join("renamed portable.exe");
        fs::write(&exe, b"original").unwrap();
        fs::write(staging.join("new.exe"), b"invalid executable").unwrap();
        let error = apply_portable(&exe, &staging, "1.4.0").unwrap_err();
        assert!(error.to_string().contains("previous version was restored"));
        assert_eq!(fs::read(exe).unwrap(), b"original");
    }
}
