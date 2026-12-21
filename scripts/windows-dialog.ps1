param(
    [Parameter(Mandatory)][string]$Title,
    [Parameter(Mandatory)][string]$Path,
    [Parameter(Mandatory)][int]$AppProcessId
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class DialogWindow {
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    private delegate bool EnumChildProc(IntPtr hwnd, IntPtr data);
    [DllImport("user32.dll")] private static extern bool EnumChildWindows(IntPtr hwnd, EnumChildProc callback, IntPtr data);
    [DllImport("user32.dll")] private static extern int GetDlgCtrlID(IntPtr hwnd);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern int GetClassName(IntPtr hwnd, StringBuilder name, int length);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern IntPtr SendMessage(IntPtr hwnd, uint msg, IntPtr key, string value);
    [DllImport("user32.dll")] private static extern bool PostMessage(IntPtr hwnd, uint msg, IntPtr key, IntPtr value);
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr hwnd);
    public static void Confirm(IntPtr window) {
        PostMessage(window, 0x0111, new IntPtr(1), IntPtr.Zero);
    }
    public static bool SetFilename(IntPtr window, string value, int id) {
        IntPtr edit = IntPtr.Zero;
        EnumChildWindows(window, (child, unused) => {
            StringBuilder name = new StringBuilder(128);
            GetClassName(child, name, name.Capacity);
            if (name.ToString() == "Edit" && GetDlgCtrlID(child) == id) {
                edit = child;
                return false;
            }
            return true;
        }, IntPtr.Zero);
        return edit != IntPtr.Zero && SendMessage(edit, 0x000C, IntPtr.Zero, value) != IntPtr.Zero;
    }
}
'@
$processCondition = [System.Windows.Automation.PropertyCondition]::new(
    [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $AppProcessId)
$condition = [System.Windows.Automation.AndCondition]::new($processCondition,
    [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, $Title))
$rootElement = [System.Windows.Automation.AutomationElement]::RootElement
$appCondition = [System.Windows.Automation.AndCondition]::new($processCondition,
    [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, 'NZN Photo Studio V1'))
$window = $null
for ($i = 0; $i -lt 60 -and !$window; $i++) {
    $window = $rootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, $condition)
    if (!$window) {
        $application = $rootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, $appCondition)
        if ($application) {
            $window = $application.FindFirst([System.Windows.Automation.TreeScope]::Children, $condition)
        }
    }
    if (!$window) { Start-Sleep -Milliseconds 100 }
}
if (!$window) {
    $childNames = if ($application) {
        $application.FindAll([System.Windows.Automation.TreeScope]::Children, [System.Windows.Automation.Condition]::TrueCondition) |
            ForEach-Object { $_.Current.Name }
    }
    throw "Native dialog not found: $Title. Studio child windows: $($childNames -join ', ')."
}

[DialogWindow]::SetForegroundWindow([IntPtr]$window.Current.NativeWindowHandle) | Out-Null
Start-Sleep -Milliseconds 200
$handle = [IntPtr]$window.Current.NativeWindowHandle
$chooseImport = $Title -ne 'Choose export folder'
$control = if ($chooseImport) { 1148 } else { 1152 }
if (![DialogWindow]::SetFilename($handle, $Path, $control)) {
    throw 'Could not set the native dialog path.'
}
[DialogWindow]::Confirm($handle)
if (!$chooseImport) {
    Start-Sleep -Milliseconds 350
    if ([DialogWindow]::IsWindow($handle)) {
        [DialogWindow]::SetFilename($handle, '', $control) | Out-Null
        [DialogWindow]::Confirm($handle)
    }
}
