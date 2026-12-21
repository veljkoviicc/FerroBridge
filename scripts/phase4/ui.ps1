param(
  [string]$Action = 'click',
  [int]$X = 0,
  [int]$Y = 0,
  [string]$Text = ''
)
# Small UI driver for the fullscreen client on the interactive desktop (2560x1440):
#   -Action click  -X 640 -Y 360        left click at pixel
#   -Action move   -X 640 -Y 360        move cursor only
#   -Action keys   -Text "text"         SendKeys to the focused window
#   -Action title                       print foreground window title
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public class Ui {
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  public static void Click() { mouse_event(2,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(60); mouse_event(4,0,0,0,UIntPtr.Zero); }
}
"@
Add-Type -AssemblyName System.Windows.Forms
switch ($Action) {
  'click' { [Ui]::SetCursorPos($X, $Y) | Out-Null; Start-Sleep -Milliseconds 150; [Ui]::Click(); Start-Sleep -Milliseconds 200; Write-Output "clicked $X,$Y" }
  'move'  { [Ui]::SetCursorPos($X, $Y) | Out-Null; Write-Output "moved $X,$Y" }
  'keys'  { [System.Windows.Forms.SendKeys]::SendWait($Text); Write-Output "keys sent" }
  'title' {
    $sb = New-Object System.Text.StringBuilder 256
    [Ui]::GetWindowText([Ui]::GetForegroundWindow(), $sb, 256) | Out-Null
    Write-Output ("FOREGROUND: {0}" -f $sb.ToString())
  }
}
