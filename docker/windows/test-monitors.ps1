# Run in a fresh Windows PowerShell process in the interactive desktop.
param(
    [ValidateRange(1, 16)][int]$Expected = 2,
    [ValidateRange(0, 300)][int]$CaptureAfter
)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class IrysDpi {
    [DllImport("user32.dll", SetLastError=true)]
    public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")]
    public static extern IntPtr GetDC(IntPtr window);
    [DllImport("user32.dll")]
    public static extern int ReleaseDC(IntPtr window, IntPtr dc);
    [DllImport("gdi32.dll", SetLastError=true)]
    public static extern bool BitBlt(IntPtr dest, int dx, int dy, int width, int height,
        IntPtr source, int x, int y, uint operation);
}
'@
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$previous = [IrysDpi]::SetThreadDpiAwarenessContext([IntPtr](-4))
if ($previous -eq [IntPtr]::Zero) { throw 'Cannot read per-monitor pixel coordinates.' }
try {
    $screens = [System.Windows.Forms.Screen]::AllScreens
    $screens | Select-Object DeviceName, Primary, Bounds | Format-Table | Out-Host
    if ($screens.Count -ne $Expected) {
        throw "Expected $Expected displays. Check Virtual Driver Control and Extend mode."
    }
    if ($PSBoundParameters.ContainsKey('CaptureAfter')) {
        $folder = Join-Path ([Environment]::GetFolderPath('MyPictures')) ("IRYS-" + (Get-Date -Format 'yyyyMMdd-HHmmss'))
        New-Item -ItemType Directory -Path $folder | Out-Null
        Write-Host "Start a break now. Capturing all screens in $CaptureAfter seconds."
        Start-Sleep -Seconds $CaptureAfter
        $index = 0
        foreach ($screen in $screens) {
            $index++
            $b = $screen.Bounds
            $bitmap = [System.Drawing.Bitmap]::new($b.Width, $b.Height)
            try {
                $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
                try {
                    # SRCCOPY | CAPTUREBLT includes layered overlay windows.
                    $source = [IrysDpi]::GetDC([IntPtr]::Zero)
                    if ($source -eq [IntPtr]::Zero) { throw 'Desktop capture unavailable.' }
                    try {
                        $dest = $graphics.GetHdc()
                        try {
                            if (-not [IrysDpi]::BitBlt($dest, 0, 0, $b.Width, $b.Height, $source, $b.X, $b.Y, 0x40CC0020)) {
                                throw "Capture failed for screen $index."
                            }
                        } finally { $graphics.ReleaseHdc($dest) }
                    } finally { [void][IrysDpi]::ReleaseDC([IntPtr]::Zero, $source) }
                } finally { $graphics.Dispose() }
                $bitmap.Save((Join-Path $folder "screen-$index.png"), [System.Drawing.Imaging.ImageFormat]::Png)
            } finally { $bitmap.Dispose() }
        }
        Write-Host "Review the images in $folder for coverage and countdown alignment."
    }
} finally {
    [void][IrysDpi]::SetThreadDpiAwarenessContext($previous)
}
