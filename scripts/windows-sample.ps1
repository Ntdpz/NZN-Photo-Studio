param([Parameter(Mandatory)][int]$AppProcessId)

$ErrorActionPreference = 'Stop'
while (Get-Process -Id $AppProcessId -ErrorAction SilentlyContinue) {
    $tree = @(Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe'")
    $ids = @($AppProcessId)
    do {
        $extra = @($tree | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids } | ForEach-Object ProcessId)
        $ids += $extra
    } while ($extra.Count -gt 0)
    $processes = @(Get-Process -Id $ids -ErrorAction SilentlyContinue)
    $app = @($processes | Where-Object Id -EQ $AppProcessId)
    [pscustomobject]@{
        time = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds()
        appCpu = [double]($app.CPU | Measure-Object -Sum).Sum
        cpu = [double]($processes.CPU | Measure-Object -Sum).Sum
        appWorkingMiB = [int](($app.WorkingSet64 | Measure-Object -Sum).Sum / 1MB)
        treeWorkingMiB = [int](($processes.WorkingSet64 | Measure-Object -Sum).Sum / 1MB)
        count = $processes.Count
    } | ConvertTo-Json -Compress
    Start-Sleep -Milliseconds 120
}
