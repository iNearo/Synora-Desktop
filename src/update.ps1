$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$repo='iNearo/Synora-Desktop'
$private=$false
try {
 $release=Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest" -TimeoutSec 15
} catch {
 $gh=Get-Command gh.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
 if (!$gh) { 'private';exit }
 $env:GH_PROMPT_DISABLED='1'
 $release=(& $gh.Source api --hostname github.com "repos/$repo/releases/latest" | ConvertFrom-Json)
 if ($LASTEXITCODE -ne 0 -or !$release) { 'private';exit }
 $private=$true
}
if ($release.tag_name -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+$' -or $release.draft -or $release.prerelease) {throw 'Not stable'}
if ([version]$release.tag_name.Substring(1) -le [version]$env:SYNORA_VER) { 'current';exit }
$asset=@($release.assets | Where-Object name -ceq 'Synora.zip')
if ($asset.Count -ne 1 -or $asset[0].digest -notmatch '^sha256:[a-f0-9]{64}$' -or $asset[0].size -gt 52428800) {throw 'Bad asset'}
$dir=Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
[void][IO.Directory]::CreateDirectory($dir)
$zip=Join-Path $dir 'Synora.zip'
$exe=$env:SYNORA_EXE
$temp=$exe+'.'+[Guid]::NewGuid().ToString()+'.tmp'
try {
 if ($private) {
  & $gh.Source release download $release.tag_name -R "github.com/$repo" -p Synora.zip -O $zip
  if ($LASTEXITCODE) {throw 'Download failed'}
 } else {Invoke-WebRequest -UseBasicParsing "https://github.com/$repo/releases/download/$($release.tag_name)/Synora.zip" -OutFile $zip -TimeoutSec 90}
 if (('sha256:'+(Get-FileHash $zip -Algorithm SHA256).Hash) -ne $asset[0].digest) {throw 'Checksum failed'}
 Add-Type -AssemblyName System.IO.Compression.FileSystem
 $z=[IO.Compression.ZipFile]::OpenRead($zip)
 try {
  $entry=$z.GetEntry('Synora.exe'); if (!$entry -or $entry.Length -gt 104857600) {throw 'Unexpected archive'}
  [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$temp)
 } finally {$z.Dispose()}
 if ([Diagnostics.FileVersionInfo]::GetVersionInfo($temp).ProductName -ne 'Synora') {throw 'Bad product'}
 $backup=$exe+'.'+$env:SYNORA_VER+'.previous'
 if (Test-Path -LiteralPath $backup) {throw 'Previous backup still present'}
 [IO.File]::Move($exe,$backup)
 try {[IO.File]::Move($temp,$exe)} catch {[IO.File]::Move($backup,$exe);throw}
 'ready'
} finally {
 Remove-Item -LiteralPath $temp,$zip -Force -ErrorAction SilentlyContinue
 Remove-Item -LiteralPath $dir -ErrorAction SilentlyContinue
}
