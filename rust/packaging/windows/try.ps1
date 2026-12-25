# Tries the installer that `build.ps1` has made: installs, opens a document, installs again while the
# app runs, as an update does, and uninstalls. It removes a Preview++ that is installed already, so it
# is meant for a computer that is thrown away afterwards, like the ones of GitHub.
#
#   powershell -ExecutionPolicy Bypass -File packaging\windows\try.ps1
#
# Pictures of what the app looked like are in `packages`.

$ErrorActionPreference = "Stop"
Set-Location "$PSScriptRoot\..\.."

$folder = "$env:LOCALAPPDATA\Programs\Preview++"
$setup = (Get-Item packages\previewplusplus-*-setup.exe | Sort-Object LastWriteTime)[-1].FullName
$work = Join-Path ([IO.Path]::GetTempPath()) "preview-try-$PID"
$env:PREVIEWPLUSPLUS_DATA = "$work\data"
New-Item -ItemType Directory -Force "$work\data", "$work\notes" | Out-Null

function Check($what, $holds) {
    if (-not $holds) { throw "Failed: $what" }
    Write-Output "ok   $what"
}

function Install {
    $installer = Start-Process $setup -ArgumentList "/S" -Wait -PassThru
    Check "the installer finishes" ($installer.ExitCode -eq 0)
}

function Until($what, $test) {
    for ($second = 0; $second -lt 90; $second++) {
        $answer = try { & $test } catch { $null }
        if ($answer) { Write-Output "ok   $what (after $second s)"; return }
        Start-Sleep 1
    }
    Photo "failed"
    throw "Failed: $what"
}

function Photo($name) {
    try {
        Add-Type -AssemblyName System.Windows.Forms, System.Drawing
        $screen = [Windows.Forms.Screen]::PrimaryScreen.Bounds
        $picture = New-Object Drawing.Bitmap $screen.Width, $screen.Height
        [Drawing.Graphics]::FromImage($picture).CopyFromScreen($screen.Location, [Drawing.Point]::Empty, $screen.Size)
        $picture.Save("$PWD\packages\$name.png")
        # TEMPORARY: a small copy in the log, for a look without downloading.
        $small = New-Object Drawing.Bitmap $picture, 800, ([int](800 * $screen.Height / $screen.Width))
        $bytes = New-Object IO.MemoryStream
        $small.Save($bytes, [Drawing.Imaging.ImageFormat]::Jpeg)
        $text = [Convert]::ToBase64String($bytes.ToArray())
        for ($at = 0; $at -lt $text.Length; $at += 4000) {
            [Console]::WriteLine("picture $name " + $text.Substring($at, [Math]::Min(4000, $text.Length - $at)))
        }
    } catch { Write-Output "There is no picture of the screen: $_" }
}

# What the running app answers.
function Ask($path) {
    $app = Get-Content "$work\data\running.json" | ConvertFrom-Json
    Invoke-RestMethod "http://127.0.0.1:$($app.port)/api/$path" -Headers @{ Authorization = "Bearer $($app.token)" }
}

function UserPath { [Environment]::GetEnvironmentVariable("Path", "User") }

$before = UserPath
Install
Check "the programs are there" ((Test-Path "$folder\previewplusplus.exe") -and (Test-Path "$folder\uninstall.exe"))
Check "ppp is in the path" ((UserPath) -like "*$folder*")
Check "ppp runs" ((& "$folder\ppp.exe" --version) -match "^ppp \d")

Set-Content "$work\notes\Lecture.md" "# Lecture`n`nThe area is `$\pi r^2`$.`n`n- [ ] Read chapter 2" -Encoding utf8
Set-Content "$work\notes\hello.py" "def hello(name):`n    print(f`"Hello {name}`")`n`n`nhello(`"Windows`")" -Encoding utf8
$found = & "$folder\ppp.exe" search chapter "$work\notes" | ConvertFrom-Json
Check "ppp searches" ($found.matches[0].line -eq 5)

# The page itself tells the server what is open, so this only holds once everything has been drawn.
& "$folder\ppp.exe" "$work\notes\Lecture.md"
Until "the app shows a note" { (Ask recents | ConvertTo-Json -Depth 9) -like "*Lecture.md*" }
Start-Sleep 4
Photo "note"
& "$folder\ppp.exe" "$work\notes\hello.py"
Until "the running app takes over the next file" { (Ask recents | ConvertTo-Json -Depth 9) -like "*hello.py*" }
Start-Sleep 4
Photo "code"

Install
Check "the app goes on while it is replaced" ((Ask capabilities) -ne $null)
Get-Process previewplusplus | Stop-Process -Force
Start-Sleep 2
Remove-Item "$work\data\running.json" -ErrorAction SilentlyContinue
& "$folder\ppp.exe"
Until "the new one starts" { Ask capabilities }
Get-Process previewplusplus | Stop-Process -Force
Start-Sleep 2

# It copies itself first, so waiting for this process alone is not enough.
Start-Process "$folder\uninstall.exe" -ArgumentList "/S" -Wait
Until "nothing is left" { -not (Test-Path "$folder\previewplusplus.exe") -and -not (Test-Path "$folder\uninstall.exe") }
if ((UserPath) -ne $before) { Write-Output "before: $before", "now:    $(UserPath)" }
Check "the path is as before" ((UserPath) -eq $before)
Check "the notes are still there" (Test-Path "$work\notes\Lecture.md")
Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
