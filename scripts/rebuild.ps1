param(
    [ValidateSet('dev', 'release')]
    [string] $Profile = 'release'
)

$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
try {
    $target = Join-Path $PWD 'target'
    if ((Test-Path -LiteralPath $target) -and
        ((Get-Item -LiteralPath $target).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        throw 'Refusing to clean a linked target directory.'
    }

    # Scope both commands to this package and profile, keeping dependency builds.
    $options = @('--locked', '--package', 'xiaoxiao-pet', '--profile', $Profile, '--target-dir', $target)
    cargo clean @options
    if ($LASTEXITCODE -ne 0) { throw 'Cargo clean failed. Rebuild cancelled.' }

    cargo build @options
    if ($LASTEXITCODE -ne 0) { throw 'Cargo build failed.' }
} finally {
    Pop-Location
}
