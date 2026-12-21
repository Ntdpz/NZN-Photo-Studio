param([string]$Directory = '.test-output/input')

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$folder = (New-Item -ItemType Directory -Force $Directory).FullName
$bitmap = [System.Drawing.Bitmap]::new(6000, 4000)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$random = [System.Random]::new(42)
$graphics.Clear([System.Drawing.Color]::SteelBlue)
for ($i = 0; $i -lt 1700; $i++) {
    $x = $random.Next(6000)
    $y = $random.Next(4000)
    $color = [System.Drawing.Color]::FromArgb(190, $random.Next(255), $random.Next(255), $random.Next(255))
    $brush = [System.Drawing.SolidBrush]::new($color)
    $graphics.FillEllipse($brush, $x, $y, $random.Next(50, 750), $random.Next(50, 650))
    $brush.Dispose()
}
$graphics.Dispose()
$bitmap.Save((Join-Path $folder 'Landscape A.jpg'), [System.Drawing.Imaging.ImageFormat]::Jpeg)
$bitmap.Dispose()

$png = [System.Drawing.Bitmap]::new(1200, 900)
$graphics = [System.Drawing.Graphics]::FromImage($png)
$graphics.Clear([System.Drawing.Color]::Transparent)
$graphics.FillEllipse([System.Drawing.Brushes]::DarkSeaGreen, 120, 100, 950, 640)
$graphics.FillEllipse([System.Drawing.Brushes]::Wheat, 450, 250, 290, 290)
$graphics.Dispose()
$png.Save((Join-Path $folder 'Transparent.png'), [System.Drawing.Imaging.ImageFormat]::Png)
$png.Dispose()
[System.IO.File]::WriteAllBytes((Join-Path $folder 'Broken.jpg'), [byte[]]@(255, 216, 0, 1, 2))
