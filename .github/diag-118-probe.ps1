param([string]$keepText, [string]$proj)
$keep = $keepText -split ','
Get-ChildItem Env: | Where-Object { $keep -notcontains $_.Name } | ForEach-Object { [Environment]::SetEnvironmentVariable($_.Name, $null) }
Set-Location $proj
$env:CARGO_TARGET_DIR = Join-Path $proj ('t-' + [guid]::NewGuid())
$out = cargo build 2>&1 | Out-String
if ($LASTEXITCODE -eq 0) { 'RESULT: LINKED' } else { 'RESULT: FAILED'; ($out -split "`n" | Select-Object -Last 14) -join "`n" }
