Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

& cargo install --path $PSScriptRoot --locked --force
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}
