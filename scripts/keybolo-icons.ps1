# Regenerates keybolo's Windows icon assets from the brand logo.
#
#   resources/windows/keybolo.ico   app/installer/uninstaller icon
#                                  (the logo at 256, the orb signature at 128-16)
#   resources/windows/tray-32.rgba  the monochrome tray mark, raw 32x32 RGBA
#
# Previews are written outside the repo (design/icons-preview) so they can be
# eyeballed without embedding them.
[CmdletBinding()]
param(
    [string]$Logo,
    [string]$PreviewDir
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
if (-not $Logo) { $Logo = Join-Path $root 'resources\brand\logo.png' }
if (-not $PreviewDir) { $PreviewDir = Join-Path $root '..\design\icons-preview' }
$outDir = Join-Path $root 'resources\windows'
New-Item -ItemType Directory -Force $PreviewDir | Out-Null

function New-Canvas([int]$size) {
    $bmp = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    @($bmp, $g)
}

# The full logo, centred on a transparent square. The logo's own transparent
# margin is trimmed first so the mark fills the small sizes too.
function New-LogoMark([int]$size, [System.Drawing.Bitmap]$Source) {
    $bmp, $g = New-Canvas $size
    $bounds = Get-ContentBounds $Source
    $trimmed = $Source.Clone($bounds, $Source.PixelFormat)
    try {
        $pad = [math]::Max(1, [math]::Round($size * 0.03))
        $avail = $size - 2 * $pad
        $scale = [math]::Min($avail / $trimmed.Width, $avail / $trimmed.Height)
        $w = [int][math]::Round($trimmed.Width * $scale)
        $h = [int][math]::Round($trimmed.Height * $scale)
        $g.DrawImage($trimmed, [int](($size - $w) / 2), [int](($size - $h) / 2), $w, $h)
    } finally {
        $trimmed.Dispose()
    }
    $g.Dispose()
    $bmp
}

# The rectangle of `bmp` that holds anything not fully transparent.
function Get-ContentBounds([System.Drawing.Bitmap]$bmp) {
    $minX = $bmp.Width; $minY = $bmp.Height; $maxX = -1; $maxY = -1
    for ($y = 0; $y -lt $bmp.Height; $y++) {
        for ($x = 0; $x -lt $bmp.Width; $x++) {
            if ($bmp.GetPixel($x, $y).A -gt 8) {
                if ($x -lt $minX) { $minX = $x }
                if ($y -lt $minY) { $minY = $y }
                if ($x -gt $maxX) { $maxX = $x }
                if ($y -gt $maxY) { $maxY = $y }
            }
        }
    }
    if ($maxX -lt 0) {
        return [System.Drawing.Rectangle]::new(0, 0, $bmp.Width, $bmp.Height)
    }
    [System.Drawing.Rectangle]::new($minX, $minY, $maxX - $minX + 1, $maxY - $minY + 1)
}

# The tray mark: the brand logo as a solid white silhouette with alpha,
# tinted by the host (white on a dark panel, black on a light one).
function New-TrayMark([int]$size, [System.Drawing.Bitmap]$Source) {
    $mark = New-LogoMark $size $Source
    $bmp = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    for ($y = 0; $y -lt $size; $y++) {
        for ($x = 0; $x -lt $size; $x++) {
            $a = $mark.GetPixel($x, $y).A
            $bmp.SetPixel($x, $y, [System.Drawing.Color]::FromArgb($a, 255, 255, 255))
        }
    }
    $mark.Dispose()
    $bmp
}

function Get-BitmapBytes([System.Drawing.Bitmap]$bmp, [switch]$Png) {
    $ms = [System.IO.MemoryStream]::new()
    if ($Png) {
        $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    } else {
        # Classic 32-bit DIB entry: header, bottom-up BGRA, then the AND mask.
        $size = $bmp.Width
        $bw = [System.IO.BinaryWriter]::new($ms)
        $bw.Write([uint32]40); $bw.Write([int32]$size); $bw.Write([int32]($size * 2))
        $bw.Write([uint16]1); $bw.Write([uint16]32)
        $bw.Write([uint32]0); $bw.Write([uint32]($size * $size * 4))
        $bw.Write([int32]0); $bw.Write([int32]0); $bw.Write([uint32]0); $bw.Write([uint32]0)
        for ($y = $size - 1; $y -ge 0; $y--) {
            for ($x = 0; $x -lt $size; $x++) {
                $c = $bmp.GetPixel($x, $y)
                $bw.Write($c.B); $bw.Write($c.G); $bw.Write($c.R); $bw.Write($c.A)
            }
        }
        $maskRow = [int]([math]::Ceiling($size / 32.0) * 4)
        for ($y = $size - 1; $y -ge 0; $y--) {
            $row = [byte[]]::new($maskRow)
            for ($x = 0; $x -lt $size; $x++) {
                if ($bmp.GetPixel($x, $y).A -eq 0) {
                    $i = [math]::Floor($x / 8)
                    $row[$i] = $row[$i] -bor (0x80 -shr ($x % 8))
                }
            }
            $bw.Write($row)
        }
        $bw.Flush()
    }
    $bytes = $ms.ToArray()
    $ms.Dispose()
    # The comma keeps the pipeline from unrolling the byte array into single bytes.
    , $bytes
}

function Write-Ico([string]$path, $entries) {
    $images = foreach ($entry in $entries) {
        [pscustomobject]@{
            size  = $entry.size
            bytes = Get-BitmapBytes $entry.bmp -Png:($entry.size -ge 256)
        }
    }
    $fs = [System.IO.File]::Create($path)
    $bw = [System.IO.BinaryWriter]::new($fs)
    $bw.Write([uint16]0); $bw.Write([uint16]1); $bw.Write([uint16]$images.Count)
    $offset = 6 + 16 * $images.Count
    foreach ($image in $images) {
        $dim = if ($image.size -ge 256) { 0 } else { $image.size }
        $bw.Write([byte]$dim); $bw.Write([byte]$dim); $bw.Write([byte]0); $bw.Write([byte]0)
        $bw.Write([uint16]1); $bw.Write([uint16]32)
        $bw.Write([uint32]$image.bytes.Length); $bw.Write([uint32]$offset)
        $offset += $image.bytes.Length
    }
    foreach ($image in $images) { $bw.Write($image.bytes) }
    $bw.Flush(); $bw.Dispose(); $fs.Dispose()
}

function Write-Rgba([string]$path, [System.Drawing.Bitmap]$bmp) {
    $bytes = [System.Collections.Generic.List[byte]]::new()
    for ($y = 0; $y -lt $bmp.Height; $y++) {
        for ($x = 0; $x -lt $bmp.Width; $x++) {
            $c = $bmp.GetPixel($x, $y)
            $bytes.Add($c.R); $bytes.Add($c.G); $bytes.Add($c.B); $bytes.Add($c.A)
        }
    }
    [System.IO.File]::WriteAllBytes($path, $bytes.ToArray())
}

$logoBitmap = [System.Drawing.Bitmap]::FromFile((Resolve-Path $Logo).Path)
try {
    $entries = @(
        @{ size = 256; bmp = New-LogoMark 256 $logoBitmap },
        @{ size = 128; bmp = New-LogoMark 128 $logoBitmap },
        @{ size = 64;  bmp = New-LogoMark 64 $logoBitmap },
        @{ size = 48;  bmp = New-LogoMark 48 $logoBitmap },
        @{ size = 32;  bmp = New-LogoMark 32 $logoBitmap },
        @{ size = 24;  bmp = New-LogoMark 24 $logoBitmap },
        @{ size = 16;  bmp = New-LogoMark 16 $logoBitmap }
    )
    Write-Ico (Join-Path $outDir 'keybolo.ico') $entries

    $tray = New-TrayMark 32 $logoBitmap
    Write-Rgba (Join-Path $outDir 'tray-32.rgba') $tray

    foreach ($entry in $entries) {
        $entry.bmp.Save((Join-Path $PreviewDir "icon-$($entry.size).png"), [System.Drawing.Imaging.ImageFormat]::Png)
        $entry.bmp.Dispose()
    }
    # Tray preview composited on the dark HUD colour, as a taskbar would show it.
    $preview = [System.Drawing.Bitmap]::new(64, 64)
    $pg = [System.Drawing.Graphics]::FromImage($preview)
    $pg.Clear([System.Drawing.Color]::FromArgb(11, 10, 18))
    $pg.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
    $pg.DrawImage($tray, 16, 16, 32, 32)
    $preview.Save((Join-Path $PreviewDir 'tray-32-on-dark.png'), [System.Drawing.Imaging.ImageFormat]::Png)
    $pg.Dispose(); $preview.Dispose(); $tray.Dispose()
} finally {
    $logoBitmap.Dispose()
}
Write-Output (Join-Path $outDir 'keybolo.ico')
Write-Output (Join-Path $outDir 'tray-32.rgba')
