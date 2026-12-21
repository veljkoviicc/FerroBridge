param(
  [string]$Action = 'click',
  [int]$X = 0,
  [int]$Y = 0,
  [string]$Text = ''
)
# UI driver using SendInput with absolute coordinates normalized to the primary screen
# (2560x1440). SDL raw input ignores SetCursorPos warps less reliably than SendInput.
Add-Type @"
using System; using System.Runtime.InteropServices;
public class Ui2 {
  [StructLayout(LayoutKind.Sequential)] public struct MOUSEINPUT { public int dx; public int dy; public uint mouseData; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
  [StructLayout(LayoutKind.Sequential)] public struct KEYBDINPUT { public ushort wVk; public ushort wScan; public uint dwFlags; public uint time; public IntPtr dwExtraInfo; }
  [StructLayout(LayoutKind.Explicit)] public struct INPUTUNION { [FieldOffset(0)] public MOUSEINPUT mi; [FieldOffset(0)] public KEYBDINPUT ki; }
  [StructLayout(LayoutKind.Sequential)] public struct INPUT { public uint type; public INPUTUNION u; }
  [DllImport("user32.dll", SetLastError=true)] public static extern uint SendInput(uint n, INPUT[] inputs, int size);
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  public struct POINT { public int X; public int Y; }
  public static void Move(int ax, int ay) { // ax,ay in 0..65535
    INPUT[] a = new INPUT[1]; a[0].type = 0; a[0].u.mi.dx = ax; a[0].u.mi.dy = ay; a[0].u.mi.dwFlags = 0x0001 | 0x8000;
    SendInput(1, a, Marshal.SizeOf(typeof(INPUT)));
  }
  public static void Button(uint downFlag, uint upFlag) {
    INPUT[] a = new INPUT[2];
    a[0].type = 0; a[0].u.mi.dwFlags = downFlag; a[1].type = 0; a[1].u.mi.dwFlags = upFlag;
    SendInput(2, a, Marshal.SizeOf(typeof(INPUT)));
  }
  public static string Pos() { POINT p; GetCursorPos(out p); return p.X + "," + p.Y; }
}
"@
$sw = 2560; $sh = 1440
switch ($Action) {
  'click' {
    $nx = [uint32]([math]::Round($X * 65535.0 / ($sw - 1)))
    $ny = [uint32]([math]::Round($Y * 65535.0 / ($sh - 1)))
    [Ui2]::Move([int]$nx, [int]$ny)
    Start-Sleep -Milliseconds 400
    Write-Output ("cursor now at " + [Ui2]::Pos())
    [Ui2]::Button(0x0002, 0x0004)
    Start-Sleep -Milliseconds 250
    Write-Output "SendInput click $X,$Y (norm $nx,$ny)"
  }
  'move' {
    $nx = [uint32]([math]::Round($X * 65535.0 / ($sw - 1)))
    $ny = [uint32]([math]::Round($Y * 65535.0 / ($sh - 1)))
    [Ui2]::Move([int]$nx, [int]$ny)
    Write-Output ("cursor now at " + [Ui2]::Pos())
  }
  'pos' { Write-Output ("cursor at " + [Ui2]::Pos()) }
  'keys' {
    Add-Type -AssemblyName System.Windows.Forms
    [System.Windows.Forms.SendKeys]::SendWait($Text)
    Write-Output "keys sent"
  }
}
