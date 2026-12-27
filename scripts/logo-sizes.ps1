<#
  Writes the taskbar sizes of the package logo into src-tauri\package\Assets.
  Without "unplated" sizes, the taskbar draws the logo small on a plate in
  the accent colour (BackgroundColor is transparent). The identity package
  indexes them in resources.pri (scripts/identity-package.ps1).
  Run again after changing src-tauri\icons\icon.png.
#>
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path -Parent $PSScriptRoot
$source = [System.Drawing.Image]::FromFile((Join-Path $root 'src-tauri\icons\icon.png'))
$assets = Join-Path $root 'src-tauri\package\Assets'
try {
  foreach ($size in 16, 20, 24, 30, 32, 36, 40, 48, 64, 256) {
    $bitmap = New-Object System.Drawing.Bitmap $size, $size
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $graphics.DrawImage($source, 0, 0, $size, $size)
    $graphics.Dispose()
    # Same picture for dark and light taskbars: the logo brings its own dark square.
    foreach ($form in 'unplated', 'lightunplated') {
      $bitmap.Save((Join-Path $assets "Square44x44Logo.targetsize-${size}_altform-$form.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    }
    $bitmap.Dispose()
  }
} finally {
  $source.Dispose()
}
Write-Host "Taskbar logo sizes written to $assets"
