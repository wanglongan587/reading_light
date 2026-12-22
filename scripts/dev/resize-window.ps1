param(
  [string]$Title = '微光阅读',
  [int]$Width = 1280,
  [int]$Height = 820,
  [int]$X = -1,
  [int]$Y = -1,
  [int]$ProcessId = 0
)
# Resize a native window by title (used to capture the shell at fixed viewport sizes).
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/dev/resize-window.ps1 -Title 微光阅读 -Width 1024 -Height 720
$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public class WinSize {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr hWnd, StringBuilder sb, int max);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
  public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc lpEnumFunc, IntPtr lParam);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
}
'@
[WinSize]::SetProcessDPIAware() | Out-Null

$target = [IntPtr]::Zero
$wantPid = [uint32]$ProcessId
$cb = [WinSize+EnumProc]{
  param($hWnd, $lParam)
  if (-not [WinSize]::IsWindowVisible($hWnd)) { return $true }
  $sb = New-Object System.Text.StringBuilder 512
  [void][WinSize]::GetWindowTextW($hWnd, $sb, 512)
  $t = $sb.ToString()
  $pidOut = [uint32]0
  [void][WinSize]::GetWindowThreadProcessId($hWnd, [ref]$pidOut)
  if ($wantPid -ne 0 -and $pidOut -ne $wantPid) { return $true }
  if ($wantPid -eq 0 -and ($t -notlike "*$Title*")) { return $true }
  $script:target = $hWnd
  return $false
}
[void][WinSize]::EnumWindows($cb, [IntPtr]::Zero)
if ($target -eq [IntPtr]::Zero) { throw "window not found (Title='$Title', ProcessId=$ProcessId)" }

$r = New-Object WinSize+RECT
[void][WinSize]::GetWindowRect($target, [ref]$r)
$newX = if ($X -ge 0) { $X } else { $r.Left }
$newY = if ($Y -ge 0) { $Y } else { $r.Top }
# SWP_NOZORDER | SWP_NOACTIVATE
[void][WinSize]::SetWindowPos($target, [IntPtr]::Zero, $newX, $newY, $Width, $Height, 0x0004 -bor 0x0010)
[void][WinSize]::GetWindowRect($target, [ref]$r)
"resized to {0}x{1} at {2},{3}" -f ($r.Right - $r.Left), ($r.Bottom - $r.Top), $r.Left, $r.Top
