param(
  [string]$Action = 'click',
  [int]$X = 0,
  [int]$Y = 0,
  [string]$Text = ''
)
# Focus-safe UI driver: activates the Rust client window, verifies it is the foreground
# window, then clicks at physical pixel (X,Y). Refuses to click if the game is not foreground.
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public class Ui3 {
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; }
  [DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  public static string Fg() { var sb = new StringBuilder(128); GetWindowText(GetForegroundWindow(), sb, 128); return sb.ToString(); }
  public static void Click() { mouse_event(2,0,0,0,UIntPtr.Zero); System.Threading.Thread.Sleep(80); mouse_event(4,0,0,0,UIntPtr.Zero); }
}
"@
$ws = New-Object -ComObject WScript.Shell
$p = Get-Process RustClient -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $p) { Write-Output 'NO_RUSTCLIENT'; exit 2 }
if ($Action -eq 'fg') { Write-Output ("FG=" + [Ui3]::Fg()); exit 0 }
$ws.AppActivate($p.Id) | Out-Null
Start-Sleep -Milliseconds 600
if ([Ui3]::Fg() -ne 'Rust') { Start-Sleep -Milliseconds 800; if ([Ui3]::Fg() -ne 'Rust') { Write-Output ("ABORT foreground=" + [Ui3]::Fg()); exit 3 } }
switch ($Action) {
  'click' {
    $pt = New-Object Ui3+POINT
    $locked = $false
    for ($i = 0; $i -lt 15; $i++) {
      [Ui3]::SetCursorPos($X, $Y) | Out-Null
      Start-Sleep -Milliseconds 140
      [Ui3]::GetCursorPos([ref]$pt) | Out-Null
      $dx = [math]::Abs($pt.X - $X); $dy = [math]::Abs($pt.Y - $Y)
      if ($dx -le 8 -and $dy -le 8) {
        Start-Sleep -Milliseconds 120
        [Ui3]::GetCursorPos([ref]$pt) | Out-Null
        if ([math]::Abs($pt.X - $X) -le 8 -and [math]::Abs($pt.Y - $Y) -le 8) { $locked = $true; break }
      }
    }
    if ([Ui3]::Fg() -ne 'Rust') { Write-Output ("ABORT before click foreground=" + [Ui3]::Fg()); exit 3 }
    [Ui3]::GetCursorPos([ref]$pt) | Out-Null
    [Ui3]::Click()
    Write-Output ("click locked={0} cursor={1},{2} target={3},{4} fg=Rust" -f $locked, $pt.X, $pt.Y, $X, $Y)
  }
  'move' {
    [Ui3]::SetCursorPos($X, $Y) | Out-Null
    Write-Output ("OK move {0},{1} fg={2}" -f $X, $Y, [Ui3]::Fg())
  }
  'keys' {
    Add-Type -AssemblyName System.Windows.Forms
    if ([Ui3]::Fg() -ne 'Rust') { Write-Output ("ABORT keys foreground=" + [Ui3]::Fg()); exit 3 }
    [System.Windows.Forms.SendKeys]::SendWait($Text)
    Write-Output "OK keys"
  }
}
