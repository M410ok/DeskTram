param(
    [string]$IconPath = 'C:\Users\M\Desktop\DeskTram-brand\final\icon\desktram-512.png',
    [string]$OutDir = 'C:\Users\M\Desktop\DeskTram-brand\final',
    [string]$Prefix = 'desktram'
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = $OutDir

$icon = [System.Drawing.Image]::FromFile($IconPath)

$bannerDir = Join-Path $root 'banner'
$socialDir = Join-Path $root 'social'
New-Item -ItemType Directory -Path $bannerDir -Force | Out-Null
New-Item -ItemType Directory -Path $socialDir -Force | Out-Null

$arabicTagline = 'انقل نوافذك بين الأسطح بلمسة'
$englishTagline = 'Move windows between virtual desktops'

function New-Font([string]$name, [single]$size, [System.Drawing.FontStyle]$style) {
    New-Object System.Drawing.Font($name, $size, $style, [System.Drawing.GraphicsUnit]::Pixel)
}

function New-Canvas([int]$w, [int]$h, [System.Drawing.Color]$color) {
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::ClearTypeGridFit
    $g.Clear($color)
    return @($bmp, $g)
}

function Draw-Banner([string]$path, [System.Drawing.Color]$bg, [System.Drawing.Color]$titleColor, [System.Drawing.Color]$subColor, [System.Drawing.Color]$arabicColor) {
    $w = 1280; $h = 640
    $pair = New-Canvas $w $h $bg
    $bmp = $pair[0]; $g = $pair[1]

    # أيقونة
    $g.DrawImage($icon, 90, 160, 300, 300)

    # العنوان
    $titleFont = New-Font 'Segoe UI' 96 ([System.Drawing.FontStyle]::Bold)
    $titleBrush = New-Object System.Drawing.SolidBrush $titleColor
    $g.DrawString('DeskTram', $titleFont, $titleBrush, 450, 150)

    # الوصف الإنجليزي
    $subFont = New-Font 'Segoe UI' 30 ([System.Drawing.FontStyle]::Regular)
    $subBrush = New-Object System.Drawing.SolidBrush $subColor
    $g.DrawString($englishTagline, $subFont, $subBrush, 454, 285)

    # الشعار العربي
    $arFont = New-Font 'Segoe UI' 40 ([System.Drawing.FontStyle]::Bold)
    $arBrush = New-Object System.Drawing.SolidBrush $arabicColor
    $fmt = New-Object System.Drawing.StringFormat
    $fmt.Alignment = [System.Drawing.StringAlignment]::Far
    $rect = New-Object System.Drawing.RectangleF 100, 372, 1100, 70
    $g.DrawString($arabicTagline, $arFont, $arBrush, $rect, $fmt)

    # التذييل
    $footFont = New-Font 'Segoe UI' 24 ([System.Drawing.FontStyle]::Regular)
    $footBrush = New-Object System.Drawing.SolidBrush $subColor
    $g.DrawString('Windows 10  ·  Windows 11', $footFont, $footBrush, 454, 470)

    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
}

function Draw-Square([string]$path) {
    $size = 1080
    $pair = New-Canvas $size $size ([System.Drawing.Color]::FromArgb(0, 120, 215))
    $bmp = $pair[0]; $g = $pair[1]

    $glyphSize = 420
    $g.DrawImage($icon, [int](($size - $glyphSize) / 2), 170, $glyphSize, $glyphSize)

    $titleFont = New-Font 'Segoe UI' 96 ([System.Drawing.FontStyle]::Bold)
    $white = [System.Drawing.Brushes]::White
    $fmt = New-Object System.Drawing.StringFormat
    $fmt.Alignment = [System.Drawing.StringAlignment]::Center
    $g.DrawString('DeskTram', $titleFont, $white, (New-Object System.Drawing.RectangleF 0, 640, $size, 120), $fmt)

    $arFont = New-Font 'Segoe UI' 40 ([System.Drawing.FontStyle]::Regular)
    $arFmt = New-Object System.Drawing.StringFormat
    $arFmt.Alignment = [System.Drawing.StringAlignment]::Center
    $g.DrawString($arabicTagline, $arFont, $white, (New-Object System.Drawing.RectangleF 0, 780, $size, 80), $arFmt)

    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $bmp.Dispose()
}

$darkTitle = [System.Drawing.Color]::FromArgb(255, 255, 255)
$darkSub = [System.Drawing.Color]::FromArgb(159, 179, 200)
$darkBg = [System.Drawing.Color]::FromArgb(15, 20, 25)

$lightBg = [System.Drawing.Color]::FromArgb(243, 247, 252)
$lightTitle = [System.Drawing.Color]::FromArgb(11, 27, 43)
$lightSub = [System.Drawing.Color]::FromArgb(90, 110, 130)

Draw-Banner (Join-Path $bannerDir ($Prefix + '-banner-dark-1280x640.png')) $darkBg $darkTitle $darkSub $darkTitle
Draw-Banner (Join-Path $bannerDir ($Prefix + '-banner-light-1280x640.png')) $lightBg $lightTitle $lightSub $lightTitle
Draw-Square (Join-Path $socialDir ($Prefix + '-square-1080.png'))

$icon.Dispose()
"saved: $bannerDir, $socialDir"
