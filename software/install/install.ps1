# Install the program `aporia` for the person who runs this, without administrator rights.
#
#   irm https://github.com/bhogesararam23/aporia-engine/releases/latest/download/install.ps1 | iex
#
# It downloads the archive for Windows and the list of checksums, and installs nothing if the two do not fit together.
# It writes one file, %LOCALAPPDATA%\Programs\aporia\aporia.exe, and puts that folder on your PATH.
#
#   $env:APORIA_VERSION          a version such as 0.1.0, and not the newest one
#   $env:APORIA_INSTALL_DIR      another folder
#   $env:APORIA_KEEP_PATH = 1    leave the PATH as it is

function Install-Aporia {
    $ErrorActionPreference = 'Stop'
    # The bar makes a download many times slower in Windows PowerShell 5.
    $ProgressPreference = 'SilentlyContinue'
    $repository = 'https://github.com/bhogesararam23/aporia-engine'
    $source = "It can be built from source: $repository/blob/main/documentation/getting-started.md"

    # Windows on ARM runs programs for x86-64 as well.
    if ($env:PROCESSOR_ARCHITECTURE -notin 'AMD64', 'ARM64') {
        throw "aporia was not installed: there is no archive for a $env:PROCESSOR_ARCHITECTURE processor. $source"
    }
    if ($env:APORIA_BASE_URL) {
        # For the tests: another place that has the same files. Without encryption only on this machine.
        $base = $env:APORIA_BASE_URL
        if ($base -notmatch '^(https://|http://127\.0\.0\.1:)') { throw 'APORIA_BASE_URL has to begin with https://' }
    } elseif ($env:APORIA_VERSION) {
        $base = "$repository/releases/download/v$($env:APORIA_VERSION -replace '^v')"
    } else {
        $base = "$repository/releases/latest/download"
    }
    $folder = if ($env:APORIA_INSTALL_DIR) { $env:APORIA_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\aporia' }
    $name = 'aporia-x86_64-pc-windows-msvc'
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

    $work = Join-Path ([IO.Path]::GetTempPath()) "aporia-$([Guid]::NewGuid())"
    New-Item -ItemType Directory $work | Out-Null
    try {
        Write-Output "Downloading $base/$name.zip"
        Invoke-WebRequest -UseBasicParsing "$base/$name.zip" -OutFile "$work\$name.zip"
        Invoke-WebRequest -UseBasicParsing "$base/SHA256SUMS" -OutFile "$work\SHA256SUMS"
        $line = Get-Content "$work\SHA256SUMS" | Where-Object { $_ -match "^[0-9a-f]{64} [ *]$([regex]::Escape($name))\.zip$" }
        if (@($line).Count -ne 1) { throw "aporia was not installed: the list of checksums does not have $name.zip" }
        $wanted = $line.Substring(0, 64)
        $found = (Get-FileHash -Algorithm SHA256 "$work\$name.zip").Hash.ToLowerInvariant()
        if ($found -ne $wanted) {
            throw "aporia was not installed: the archive is not the one that was published: its SHA-256 is $found and not $wanted"
        }
        Expand-Archive "$work\$name.zip" -DestinationPath "$work\unpacked"
        $program = "$work\unpacked\$name\aporia.exe"
        # Before it takes the place of one that works.
        $version = & $program --version
        if ($LASTEXITCODE -ne 0) { throw "aporia was not installed: the program does not run here. $source" }
        New-Item -ItemType Directory -Force $folder | Out-Null
        Copy-Item -Force $program (Join-Path $folder 'aporia.exe')
    } finally {
        Remove-Item -Recurse -Force $work
    }
    Write-Output "Installed: $(Join-Path $folder 'aporia.exe') ($version)"

    if (-not $env:APORIA_KEEP_PATH) {
        $mine = [Environment]::GetEnvironmentVariable('Path', 'User')
        if (($mine -split ';') -notcontains $folder) {
            [Environment]::SetEnvironmentVariable('Path', (@($folder, $mine) | Where-Object { $_ }) -join ';', 'User')
            Write-Output 'The folder is on your PATH in every new terminal.'
        }
        if (($env:Path -split ';') -notcontains $folder) { $env:Path = "$folder;$env:Path" }
    }
    Write-Output ''
    Write-Output 'Next:'
    Write-Output '  aporia new first        writes a first model, first.ap'
    Write-Output '  aporia prove first.ap   is it true for every input?'
}

# The last line, so that a script that was cut off does nothing.
Install-Aporia
