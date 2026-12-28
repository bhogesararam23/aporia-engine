# The installer for Windows against a server on this machine: it installs, and it refuses what it has to refuse.
#
# usage: test.ps1 ARCHIVE     aporia-x86_64-pc-windows-msvc.zip
param([Parameter(Mandatory)][string]$Archive)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$work = Join-Path ([IO.Path]::GetTempPath()) "aporia-test-$([Guid]::NewGuid())"
$served = New-Item -ItemType Directory "$work\served"
Copy-Item $Archive $served
$name = Split-Path -Leaf $Archive
$sum = (Get-FileHash -Algorithm SHA256 $Archive).Hash.ToLowerInvariant()
$port = 8471
$server = Start-Process python -ArgumentList '-m', 'http.server', $port, '--bind', '127.0.0.1', '--directory', "`"$served`"" -PassThru -WindowStyle Hidden
$before = [Environment]::GetEnvironmentVariable('Path', 'User')
try {
    foreach ($i in 1..50) {
        try { Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:$port/" | Out-Null; break } catch { Start-Sleep -Milliseconds 200 }
    }
    $env:APORIA_BASE_URL = "http://127.0.0.1:$port"
    $env:APORIA_INSTALL_DIR = "$work\a folder"
    $install = Get-Content -Raw "$here\install.ps1"

    function Refuses($what, $words) {
        $said = ''
        try { Invoke-Expression $install | Out-Null } catch { $said = "$_" }
        if ($said -notmatch [regex]::Escape($words)) { throw "$what`: it said '$said'" }
        if (Test-Path "$work\a folder") { throw "$what`: it left something behind" }
        Write-Output "$what is refused"
    }
    [IO.File]::WriteAllText("$served\SHA256SUMS", ('0' * 64) + "  $name`n")
    Refuses 'another archive than the one in the list' 'is not the one that was published'
    [IO.File]::WriteAllText("$served\SHA256SUMS", "nothing`n")
    Refuses 'an archive that is not in the list' 'does not have'
    [IO.File]::WriteAllText("$served\SHA256SUMS", "$sum  $name`n")
    $env:APORIA_BASE_URL = 'http://example.com'
    Refuses 'a server without encryption' 'https://'
    $env:APORIA_BASE_URL = "http://127.0.0.1:$port"

    # As it is run from the page: the text of the script, and not the file.
    Invoke-Expression $install
    if ((Get-Command aporia).Source -ne "$work\a folder\aporia.exe") { throw 'it is not on the PATH of this terminal' }
    if ([Environment]::GetEnvironmentVariable('Path', 'User') -notlike "$work\a folder*") { throw 'it is not on the PATH of the next one' }
    Push-Location $work
    aporia new first
    if ((aporia prove first.ap | Out-String) -notmatch 'PROVEN for every input') { throw 'the first model is not proven' }
    Pop-Location
    Invoke-Expression $install | Out-Null
    $paths = [Environment]::GetEnvironmentVariable('Path', 'User') -split ';'
    if (@($paths | Where-Object { $_ -eq "$work\a folder" }).Count -ne 1) { throw 'a second time puts it on the PATH twice' }
    Write-Output 'it is installed, proves a first model, and can be installed again'
} finally {
    [Environment]::SetEnvironmentVariable('Path', $before, 'User')
    Stop-Process -Id $server.Id
}
