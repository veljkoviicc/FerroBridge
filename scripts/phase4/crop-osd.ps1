param(
  [string]$OutDir = (Join-Path $PSScriptRoot 'shots'),
  [int]$W = 620,
  [int]$H = 96,
  [int]$Scale = 2
)
# Captures the primary screen and saves only the top-right OSD strip (Medal overlay: FPS/GPU/CPU/LAT),
# enlarged by $Scale, to shots/osd-HHmmss.png. Read-only screen capture; does not touch focus/input.
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System.Runtime.InteropServices;
public class DpiCrop { [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); }
"@
[DpiCrop]::SetProcessDPIAware() | Out-Null
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size)
$g.Dispose()
$x0 = $b.Width - $W
$src = New-Object System.Drawing.Rectangle $x0, 0, $W, $H
$dst = New-Object System.Drawing.Bitmap ($W * $Scale), ($H * $Scale)
$g2 = [System.Drawing.Graphics]::FromImage($dst)
$g2.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g2.DrawImage($bmp, (New-Object System.Drawing.Rectangle 0, 0, ($W * $Scale), ($H * $Scale)), $src, [System.Drawing.GraphicsUnit]::Pixel)
$g2.Dispose()
if (-not (Test-Path -LiteralPath $OutDir)) { New-Item -ItemType Directory -Force -Path $OutDir | Out-Null }
$name = 'osd-' + (Get-Date -Format 'HHmmss') + '.png'
$p = Join-Path $OutDir $name
$dst.Save($p, [System.Drawing.Imaging.ImageFormat]::Png)
$dst.Dispose(); $bmp.Dispose()
Write-Output $p
