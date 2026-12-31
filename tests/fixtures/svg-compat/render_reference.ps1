# Draws the reference PNGs in ref/ with Microsoft Edge from the test SVGs.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$work = Join-Path $env:TEMP 'tinta-svg-reference'
$ref = Join-Path $PSScriptRoot 'ref'
New-Item -ItemType Directory -Force $work, $ref | Out-Null
foreach ($svg in Get-ChildItem (Join-Path $PSScriptRoot 'svg') -Filter '*.svg' | Where-Object Name -match '^[012]\d-') {
    $shot = Join-Path $work ($svg.BaseName + '.png')
    Remove-Item $shot -ErrorAction SilentlyContinue
    $page = Join-Path $work 'page.html'
    $src = ([Uri]$svg.FullName).AbsoluteUri
    Set-Content $page "<body style='margin:0;overflow:hidden'><img src='$src' style='display:block'>"
    # Edge has a minimum window size, so take a larger shot and crop it
    Start-Process $edge -Wait -ArgumentList '--headless=new', '--disable-gpu', '--force-device-scale-factor=1',
        "--user-data-dir=`"$work\profile`"", '--window-size=800,600', "--screenshot=`"$shot`"", ([Uri]$page).AbsoluteUri
    $full = [Drawing.Bitmap]::FromFile($shot)
    $crop = $full.Clone([Drawing.Rectangle]::new(0, 0, 200, 140), $full.PixelFormat)
    $crop.Save((Join-Path $ref ($svg.BaseName + '.png')), [Drawing.Imaging.ImageFormat]::Png)
    $crop.Dispose(); $full.Dispose()
}
