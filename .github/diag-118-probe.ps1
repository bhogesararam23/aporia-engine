param([string]$keepText, [string]$proj)
$keep = $keepText -split ','
$cargo = (Get-Command cargo.exe).Source
# Mirrors the sandbox's spawn: an empty environment plus the named variables, nothing else.
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $cargo
$psi.Arguments = 'build'
$psi.WorkingDirectory = $proj
$psi.UseShellExecute = $false
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$psi.Environment.Clear()
foreach ($name in $keep) {
  $value = [Environment]::GetEnvironmentVariable($name)
  if ($null -ne $value) { $psi.Environment[$name] = $value }
}
$psi.Environment['CARGO_TARGET_DIR'] = Join-Path $proj ('t-' + [guid]::NewGuid())
$p = [System.Diagnostics.Process]::Start($psi)
$stdout = $p.StandardOutput.ReadToEndAsync()
$stderr = $p.StandardError.ReadToEnd()
$p.WaitForExit()
if ($p.ExitCode -eq 0) { 'RESULT: LINKED' } else { 'RESULT: FAILED'; ($stderr -split "`n" | Select-Object -Last 16) -join "`n" }
