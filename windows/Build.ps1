param([Parameter(Mandatory=$true)][string]$R8Jar)
$ErrorActionPreference = 'Stop'
$jar = (Resolve-Path -LiteralPath $R8Jar).Path
Push-Location (Split-Path $PSScriptRoot)
try {
    $out = 'target\WaveRelay-Enhanced'
    $classes = 'target\android-volume'
    New-Item -Type Directory -Force $out,$classes | Out-Null
    cargo build --release --locked --target-dir target
    if ($LASTEXITCODE) { throw 'cargo failed' }
    javac --release 8 -d $classes android\RelayVolume.java
    if ($LASTEXITCODE) { throw 'javac failed' }
    java -cp $jar com.android.tools.r8.D8 --min-api 30 --output $classes "$classes\RelayVolume.class"
    if ($LASTEXITCODE) { throw 'D8 failed' }
    Copy-Item "$classes\classes.dex" "$out\RelayVolume.dex" -Force
    Copy-Item 'target\release\waverelay.exe','windows\IniciarAudio.ps1','windows\WaveRelay Enhanced.cmd','README.md','README.en.md','UPSTREAM.md','LICENSE','THIRD-PARTY-NOTICES.txt' $out -Force
    Write-Host "Ready: $out"
} finally {
    Pop-Location
}
