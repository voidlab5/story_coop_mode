# Publish-Release.ps1: gets a ReVIved release onto GitHub with one last click from you.
#
# Put it beside ReVIved-<version>-Multiplayer-Windows.zip and ReVIved-<version>-release-notes.md (the newest pair
# is used). It checks the zip against the SHA-256 written in the notes, shows what will be published, then:
#  - with the GitHub CLI (gh) installed and signed in: asks you to type PUBLISH, and publishes the release on
#    DerpyLeader/ReVIved-MP (tag v<version>, the zip attached, the notes as the text);
#  - without gh: opens GitHub's "new release" page with the tag, title and text filled in, puts the text on the
#    clipboard too, and opens the folder with the zip selected: drag the zip onto the page and press Publish.
# Nothing is published without you.
$ErrorActionPreference = 'Stop'
$repo = 'DerpyLeader/ReVIved-MP'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path

function Stop-WithMessage($text) {
    Write-Host ""
    Write-Host $text -ForegroundColor Red
    exit 1
}

$zips = Get-ChildItem -Path $here -Filter 'ReVIved-*-Multiplayer-Windows.zip' |
    Where-Object { $_.Name -match '^ReVIved-(\d+)\.(\d+)\.(\d+)-Multiplayer-Windows\.zip$' } |
    Sort-Object { $null = $_.Name -match '^ReVIved-(\d+)\.(\d+)\.(\d+)-'; [int]$matches[1] * 1000000 + [int]$matches[2] * 1000 + [int]$matches[3] } -Descending
if (-not $zips) { Stop-WithMessage "No ReVIved-<version>-Multiplayer-Windows.zip next to this script ($here)." }
$zip = $zips[0]
$null = $zip.Name -match '^ReVIved-(\d+\.\d+\.\d+)-'
$version = $matches[1]
$tag = "v$version"
$title = "ReVIved $version Multi-player Test"
$notesPath = Join-Path $here "ReVIved-$version-release-notes.md"
if (-not (Test-Path $notesPath)) { Stop-WithMessage "The release notes are missing: $notesPath" }
$notes = Get-Content -Raw -Encoding UTF8 $notesPath

Write-Host "ReVIved release $version" -ForegroundColor Cyan
Write-Host "  zip:   $($zip.Name) ($([math]::Round($zip.Length / 1MB, 1)) MB)"
Write-Host "  notes: $(Split-Path -Leaf $notesPath)"
Write-Host "  to:    https://github.com/$repo/releases (tag $tag)"

# The zip must be the one the notes describe.
$hash = (Get-FileHash -Algorithm SHA256 $zip.FullName).Hash.ToLower()
if ($notes -match 'SHA-256 of the zip: `([0-9a-f]{64})`') {
    if ($matches[1] -ne $hash) { Stop-WithMessage "The zip's SHA-256 ($hash) is not the one in the notes ($($matches[1])). Not publishing." }
    Write-Host "  SHA-256 matches the notes: $hash" -ForegroundColor Green
} else {
    Stop-WithMessage "The notes have no 'SHA-256 of the zip' line. Not publishing."
}
if ($notes -match '\(fill in\)') { Stop-WithMessage "The notes still say '(fill in)'. Write what's new first." }

Write-Host ""
Write-Host "---------------- release text ----------------" -ForegroundColor DarkGray
Write-Host $notes
Write-Host "----------------------------------------------" -ForegroundColor DarkGray
Write-Host ""

$gh = Get-Command gh -ErrorAction SilentlyContinue
$signedIn = $false
if ($gh) {
    & gh auth status *> $null
    $signedIn = ($LASTEXITCODE -eq 0)
}
if ($gh -and $signedIn) {
    & gh release view $tag --repo $repo *> $null
    if ($LASTEXITCODE -eq 0) { Stop-WithMessage "$tag is already published on $repo. Nothing to do." }
    $answer = Read-Host "Type PUBLISH to publish $title now (anything else stops)"
    if ($answer -cne 'PUBLISH') { Write-Host "Stopped. Nothing was published."; exit 0 }
    & gh release create $tag $zip.FullName --repo $repo --title $title --notes-file $notesPath --target main
    if ($LASTEXITCODE -ne 0) { Stop-WithMessage "gh could not publish it (see above)." }
    Write-Host ""
    Write-Host "Published: https://github.com/$repo/releases/tag/$tag" -ForegroundColor Green
    Start-Process "https://github.com/$repo/releases/tag/$tag"
    exit 0
}

# No gh (or not signed in): the browser does the last step.
if ($gh) { Write-Host "gh is installed but not signed in (gh auth login): using the browser instead." -ForegroundColor Yellow }
Set-Clipboard -Value $notes
$enc = [uri]::EscapeDataString
$url = "https://github.com/$repo/releases/new?tag=$($enc.Invoke($tag))&target=main&title=$($enc.Invoke($title))&body=$($enc.Invoke($notes))"
if ($url.Length -gt 7000) { $url = "https://github.com/$repo/releases/new?tag=$($enc.Invoke($tag))&target=main&title=$($enc.Invoke($title))" }
Start-Process $url
Start-Process explorer.exe "/select,`"$($zip.FullName)`""
Write-Host "GitHub's new-release page is open with the tag ($tag), title and text filled in." -ForegroundColor Green
Write-Host "The text is on your clipboard too, if the page came up empty (Ctrl+V into the big box)."
Write-Host "Last step: drag $($zip.Name) from the folder that just opened onto the page, wait for it to upload, press Publish release."
