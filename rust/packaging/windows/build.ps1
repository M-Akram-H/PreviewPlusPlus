# Builds the installer for Windows: packages\previewplusplus-<version>-x86_64-setup.exe
#
#   powershell -ExecutionPolicy Bypass -File packaging\windows\build.ps1
#
# It needs Rust from https://rustup.rs with the C++ build tools, and NSIS: winget install NSIS.NSIS

$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot\..\.."

function Run($program) {
    & $program @args
    if ($LASTEXITCODE -ne 0) { throw "$program $args ended with $LASTEXITCODE." }
}

Run rustup target add wasm32-unknown-unknown
Run cargo xtask ui
Run cargo build --release --locked --package cli --package desktop
$licenses = Run cargo xtask licenses
[IO.File]::WriteAllLines("$PWD\target\release\THIRD-PARTY-LICENSES.txt", $licenses)

# Microsoft allows every app to bring this along. It downloads WebView2 where it is missing.
$webview = "packaging\windows\MicrosoftEdgeWebview2Setup.exe"
if (-not (Test-Path $webview)) {
    Invoke-WebRequest "https://go.microsoft.com/fwlink/p/?LinkId=2124703" -OutFile $webview -UseBasicParsing
}

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$nsis = Get-Command makensis -ErrorAction SilentlyContinue
$nsis = if ($nsis) { $nsis.Source } else { "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
New-Item -ItemType Directory -Force packages | Out-Null
Run $nsis /V2 /WX "/DVERSION=$version" packaging\windows\installer.nsi
Write-Output "packages\previewplusplus-$version-x86_64-setup.exe is ready."
