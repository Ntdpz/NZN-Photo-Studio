param(
    [Parameter(Mandatory)][int]$AppProcessId,
    [Parameter(Mandatory)][string]$PathsBase64
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -ReferencedAssemblies System.Windows.Forms,System.Drawing @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

public static class FileDropDriver {
    [StructLayout(LayoutKind.Sequential)]
    private struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")]
    private static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")]
    private static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll", SetLastError=true)]
    private static extern bool SetWindowPos(IntPtr hwnd, IntPtr insertAfter, int x, int y, int width, int height, uint flags);
    [DllImport("user32.dll")]
    private static extern bool ShowWindow(IntPtr hwnd, int command);
    [DllImport("user32.dll")]
    private static extern IntPtr GetForegroundWindow();
    [DllImport("kernel32.dll")]
    private static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr hwnd, out uint process);
    [DllImport("user32.dll")]
    private static extern bool AttachThreadInput(uint from, uint to, bool attach);
    [DllImport("user32.dll")]
    private static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")]
    private static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")]
    private static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")]
    private static extern IntPtr GetAncestor(IntPtr hwnd, uint flags);
    [DllImport("user32.dll")]
    private static extern void mouse_event(uint flags, int x, int y, uint data, UIntPtr extra);

    private static void Activate(IntPtr window) {
        uint pid;
        uint current = GetCurrentThreadId();
        uint foreground = GetWindowThreadProcessId(GetForegroundWindow(), out pid);
        bool attached = foreground != 0 && foreground != current && AttachThreadInput(current, foreground, true);
        try { SetForegroundWindow(window); }
        finally { if (attached) AttachThreadInput(current, foreground, false); }
    }

    public static string Drag(IntPtr target, string[] paths) {
        SetProcessDPIAware();
        ShowWindow(target, 9);
        Activate(target);
        Rect rect;
        if (!GetWindowRect(target, out rect)) throw new InvalidOperationException("App window not found.");
        Point previous = Cursor.Position;
        int startX = rect.Left + 95;
        int startY = rect.Top + 150;
        int targetX = (rect.Left + rect.Right) / 2;
        int targetY = (rect.Top + rect.Bottom) / 2;
        DragDropEffects result = DragDropEffects.None;
        bool started = false;
        if (!SetWindowPos(target, new IntPtr(-1), 0, 0, 0, 0, 0x0043)) {
            throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
        }
        using (Form source = new Form())
        using (System.Windows.Forms.Timer deadline = new System.Windows.Forms.Timer()) {
            source.StartPosition = FormStartPosition.Manual;
            source.Bounds = new Rectangle(startX - 35, startY - 24, 70, 48);
            source.FormBorderStyle = FormBorderStyle.None;
            source.ShowInTaskbar = false;
            source.TopMost = true;
            source.MouseDown += (sender, e) => {
                started = true;
                var files = new System.Collections.Specialized.StringCollection();
                files.AddRange(paths);
                var data = new DataObject();
                data.SetFileDropList(files);
                result = source.DoDragDrop(data, DragDropEffects.Copy);
                source.Close();
            };
            deadline.Interval = 2500;
            deadline.Tick += (sender, e) => { if (!started) source.Close(); };
            source.Shown += (sender, e) => {
                IntPtr sourceHandle = source.Handle;
                ShowWindow(sourceHandle, 5);
                SetWindowPos(sourceHandle, new IntPtr(-1), 0, 0, 0, 0, 0x0043);
                Activate(sourceHandle);
                deadline.Start();
                Point sourceCenter = source.PointToScreen(new Point(30, 20));
                Thread mover = new Thread(() => {
                    Thread.Sleep(180);
                    SetCursorPos(sourceCenter.X, sourceCenter.Y);
                    if (GetAncestor(WindowFromPoint(Cursor.Position), 2) != sourceHandle) return;
                    mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
                    Thread.Sleep(170);
                    for (int step = 1; step <= 12; step++) {
                        SetCursorPos(startX + (targetX - startX) * step / 12,
                                     startY + (targetY - startY) * step / 12);
                        Thread.Sleep(22);
                    }
                    Thread.Sleep(120);
                    IntPtr landing = GetAncestor(WindowFromPoint(Cursor.Position), 2);
                    mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
                    if (landing != target) Console.WriteLine("Drop reached window " + landing + " at " + Cursor.Position + " instead of " + target);
                });
                mover.IsBackground = true;
                mover.Start();
            };
            try { Application.Run(source); }
            finally {
                SetCursorPos(previous.X, previous.Y);
                SetWindowPos(target, new IntPtr(-2), 0, 0, 0, 0, 0x0013);
            }
        }
        if (!started) throw new InvalidOperationException("The test drag source was covered by another window.");
        return result.ToString();
    }
}
'@

$process = Get-Process -Id $AppProcessId
[string[]]$paths = ConvertFrom-Json ([System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($PathsBase64)))
[FileDropDriver]::Drag($process.MainWindowHandle, $paths)
