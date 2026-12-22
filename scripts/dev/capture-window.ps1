param(
  [string]$Title = '微光阅读',
  [string]$Out = 'shot.png',
  [int]$ProcessId = 0
)
# Capture a native window to PNG even when it is occluded (PrintWindow + PW_RENDERFULLCONTENT).
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/dev/capture-window.ps1 -Title '微光阅读' -Out target/shots/x.png
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public class WinCap {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hWnd, IntPtr hdcBlt, uint nFlags);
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
[WinCap]::SetProcessDPIAware() | Out-Null

$target = [IntPtr]::Zero
$wantPid = [uint32]$ProcessId
$cb = [WinCap+EnumProc]{
  param($hWnd, $lParam)
  if (-not [WinCap]::IsWindowVisible($hWnd)) { return $true }
  $sb = New-Object System.Text.StringBuilder 512
  [void][WinCap]::GetWindowTextW($hWnd, $sb, 512)
  $t = $sb.ToString()
  $pidOut = [uint32]0
  [void][WinCap]::GetWindowThreadProcessId($hWnd, [ref]$pidOut)
  if ($wantPid -ne 0 -and $pidOut -ne $wantPid) { return $true }
  if ($wantPid -eq 0 -and ($t -notlike "*$Title*")) { return $true }
  $script:target = $hWnd
  return $false
}
[void][WinCap]::EnumWindows($cb, [IntPtr]::Zero)
if ($target -eq [IntPtr]::Zero) { throw "window not found (Title='$Title', ProcessId=$ProcessId)" }

$r = New-Object WinCap+RECT
[void][WinCap]::GetWindowRect($target, [ref]$r)
$w = $r.Right - $r.Left
$h = $r.Bottom - $r.Top
if ($w -le 0 -or $h -le 0) { throw "bad window rect $w x $h" }
$bmp = New-Object System.Drawing.Bitmap($w, $h)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
$ok = [WinCap]::PrintWindow($target, $hdc, 2)
$g.ReleaseHdc($hdc)
$g.Dispose()
$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Force -Path $dir | Out-Null }
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
Write-Output ("saved {0} ({1}x{2}) printWindow={3}" -f $Out, $w, $h, $ok)
