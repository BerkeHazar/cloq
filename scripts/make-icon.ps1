# Cloq ikonunu üretir: 256/64/48/32/16 ICO, 256 PNG ve 64x64 ham RGBA.
# Kullanım: powershell -ExecutionPolicy Bypass -File scripts/make-icon.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$assets = Join-Path $root 'assets'
New-Item -ItemType Directory -Force -Path $assets | Out-Null

function New-IconBitmap([int]$size) {
    $bmp = [System.Drawing.Bitmap]::new($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)

    $s = $size / 256.0
    $bg = [System.Drawing.Color]::FromArgb(255, 24, 27, 32)
    $orange = [System.Drawing.Color]::FromArgb(255, 232, 98, 44)
    $bgBrush = [System.Drawing.SolidBrush]::new($bg)
    $accentBrush = [System.Drawing.SolidBrush]::new($orange)

    # yuvarlatılmış kare zemin
    $pad = 8 * $s
    $radius = 58 * $s
    $w = $size - 2 * $pad
    $rect = [System.Drawing.RectangleF]::new($pad, $pad, $w, $w)
    $path = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $d = $radius * 2
    $path.AddArc($rect.X, $rect.Y, $d, $d, 180, 90)
    $path.AddArc($rect.Right - $d, $rect.Y, $d, $d, 270, 90)
    $path.AddArc($rect.Right - $d, $rect.Bottom - $d, $d, $d, 0, 90)
    $path.AddArc($rect.X, $rect.Bottom - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    $g.FillPath($bgBrush, $path)

    # üstte kurma düğmesi
    $stemW = 20 * $s
    $stem = [System.Drawing.RectangleF]::new((128 - 10) * $s, 36 * $s, $stemW, 30 * $s)
    $g.FillRectangle($accentBrush, $stem)
    $crown = [System.Drawing.RectangleF]::new((128 - 17) * $s, 28 * $s, 34 * $s, 14 * $s)
    $crownPath = [System.Drawing.Drawing2D.GraphicsPath]::new()
    $crownPath.AddEllipse($crown)
    $g.FillPath($accentBrush, $crownPath)

    # gövde halkası (üstte boşluk)
    $pen = [System.Drawing.Pen]::new($orange, (19 * $s))
    $pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $ringRect = [System.Drawing.RectangleF]::new(52 * $s, 62 * $s, 152 * $s, 152 * $s)
    $g.DrawArc($pen, $ringRect, 128, 284)

    # ibre
    $hand = [System.Drawing.Pen]::new($orange, (14 * $s))
    $hand.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $hand.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawLine($hand, 128 * $s, 138 * $s, 168 * $s, 104 * $s)
    $g.FillEllipse($accentBrush, (128 - 7) * $s, (138 - 7) * $s, 14 * $s, 14 * $s)

    $pen.Dispose()
    $hand.Dispose()
    $bgBrush.Dispose()
    $accentBrush.Dispose()
    $path.Dispose()
    $crownPath.Dispose()
    $g.Dispose()
    return $bmp
}

function Get-PngBytes([System.Drawing.Bitmap]$bmp) {
    $ms = [System.IO.MemoryStream]::new()
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bytes = $ms.ToArray()
    $ms.Dispose()
    return ,$bytes
}

$sizes = @(16, 32, 48, 64, 256)
$pngs = @{}
foreach ($size in $sizes) {
    $bmp = New-IconBitmap $size
    $pngs[$size] = Get-PngBytes $bmp
    if ($size -eq 256) { $bmp.Save((Join-Path $assets 'icon.png'), [System.Drawing.Imaging.ImageFormat]::Png) }
    $bmp.Dispose()
}

# ICO (PNG sıkıştırmalı girişler)
$icoPath = Join-Path $assets 'icon.ico'
$fs = [System.IO.File]::Create($icoPath)
$bw = [System.IO.BinaryWriter]::new($fs)
$bw.Write([UInt16]0)
$bw.Write([UInt16]1)
$bw.Write([UInt16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
foreach ($size in $sizes) {
    $bytes = $pngs[$size]
    $dim = if ($size -ge 256) { 0 } else { $size }
    $bw.Write([Byte]$dim)
    $bw.Write([Byte]$dim)
    $bw.Write([Byte]0)
    $bw.Write([Byte]0)
    $bw.Write([UInt16]1)
    $bw.Write([UInt16]32)
    $bw.Write([UInt32]$bytes.Length)
    $bw.Write([UInt32]$offset)
    $offset += $bytes.Length
}
foreach ($size in $sizes) { $bw.Write($pngs[$size]) }
$bw.Dispose()
$fs.Dispose()

# 64x64 ham RGBA (egui pencere ikonu)
$bmp64 = New-IconBitmap 64
$rect = [System.Drawing.Rectangle]::new(0, 0, 64, 64)
$data = $bmp64.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
$stride = $data.Stride
$buffer = [byte[]]::new($stride * 64)
[System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $buffer, 0, $buffer.Length)
$bmp64.UnlockBits($data)
$rgba = [byte[]]::new(64 * 64 * 4)
for ($y = 0; $y -lt 64; $y++) {
    for ($x = 0; $x -lt 64; $x++) {
        $i = $y * $stride + $x * 4
        $j = ($y * 64 + $x) * 4
        $rgba[$j] = $buffer[$i + 2]
        $rgba[$j + 1] = $buffer[$i + 1]
        $rgba[$j + 2] = $buffer[$i]
        $rgba[$j + 3] = $buffer[$i + 3]
    }
}
$bmp64.Dispose()
[System.IO.File]::WriteAllBytes((Join-Path $assets 'icon_64.rgba'), $rgba)

Get-ChildItem $assets -Filter 'icon*' | Select-Object Name, Length | Format-Table -AutoSize
