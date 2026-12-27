$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$bitmap = [Drawing.Bitmap]::new(1200, 480)
$g = [Drawing.Graphics]::FromImage($bitmap)
$g.SmoothingMode = [Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.TextRenderingHint = [Drawing.Text.TextRenderingHint]::AntiAliasGridFit
$rect = [Drawing.Rectangle]::new(0,0,1200,480)
$bg = [Drawing.Drawing2D.LinearGradientBrush]::new($rect,[Drawing.ColorTranslator]::FromHtml('#201b36'),[Drawing.ColorTranslator]::FromHtml('#493563'),18)
$g.FillRectangle($bg,$rect)
function MakeBrush([string]$color) { return [Drawing.SolidBrush]::new([Drawing.ColorTranslator]::FromHtml($color)) }
$grid = MakeBrush '#514168'
for($x=0;$x -lt 1200;$x+=24) { for($y=0;$y -lt 480;$y+=24) { $g.FillRectangle($grid,$x,$y,2,2) } }
$panel = MakeBrush '#302644'
$g.FillRectangle($panel,714,42,434,396)
$inner = MakeBrush '#382c50'
$g.FillRectangle($inner,722,50,418,380)
$accent = MakeBrush '#c4a4ff'
$g.FillRectangle($accent,56,73,48,5)
$fontTitle = [Drawing.Font]::new('Segoe UI',64,[Drawing.FontStyle]::Bold,[Drawing.GraphicsUnit]::Pixel)
$fontSub = [Drawing.Font]::new('Segoe UI',25,[Drawing.FontStyle]::Regular,[Drawing.GraphicsUnit]::Pixel)
$fontTag = [Drawing.Font]::new('Segoe UI',17,[Drawing.FontStyle]::Bold,[Drawing.GraphicsUnit]::Pixel)
$white = MakeBrush '#f7efff'
$muted = MakeBrush '#d0bedf'
$g.DrawString('Pawbit',$fontTitle,$white,52,92)
$g.DrawString('Пиксельный компаньон',$fontSub,$muted,57,185)
$g.DrawString('для Windows и Android',$fontSub,$muted,57,220)
$g.FillRectangle($panel,58,306,330,40)
$g.DrawString('v0.14  /  WINDOWS + ANDROID',$fontTag,$accent,69,316)
$g.DrawString('Пуфы · коллекции · Creator',$fontTag,$muted,58,395)
$pet = [Drawing.Image]::FromFile((Join-Path $root 'assets/puff.png'))
$g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
$g.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::Half
$g.DrawImage($pet, [Drawing.Rectangle]::new(745,73,370,288))
$g.FillRectangle($accent,780,385,300,5)
$g.DrawString('P U F F   /   0 1',$fontTag,$muted,846,398)
$out=Join-Path $root 'assets/pawbit-card.png'
$bitmap.Save($out,[Drawing.Imaging.ImageFormat]::Png)
$pet.Dispose(); $g.Dispose(); $bitmap.Dispose(); $bg.Dispose()
