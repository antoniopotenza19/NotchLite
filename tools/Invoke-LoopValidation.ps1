[CmdletBinding()]
param(
    [string]$RepoRoot = (Split-Path -Parent $PSScriptRoot),
    [Parameter(Mandatory=$true)][string]$EvidenceDirectory,
    [ValidateSet('test','debug','release','all')][string]$Checks = 'all',
    [string]$RustToolchainRoot,
    [string]$NativeToolsRoot,
    [string]$CargoCache,
    [string]$TargetDirectory
)
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
$repo=(Resolve-Path -LiteralPath $RepoRoot).Path
if (-not (Test-Path -LiteralPath (Join-Path $repo 'Cargo.toml') -PathType Leaf)) {throw 'Expected a Rust repository'}
$evidence=[IO.Path]::GetFullPath($EvidenceDirectory)
New-Item -ItemType Directory -Force -Path $evidence | Out-Null
if (-not $TargetDirectory) {$TargetDirectory=Join-Path $evidence 'target'}
$environmentNames=@('CARGO_HOME','CARGO_TARGET_DIR','RUSTC','CC_x86_64_pc_windows_gnu','AR_x86_64_pc_windows_gnu','RUSTFLAGS','CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER','PATH','TEMP','TMP','APPDATA','LOCALAPPDATA')
$previous=@{}
foreach($name in $environmentNames){$previous[$name]=[Environment]::GetEnvironmentVariable($name,'Process')}
$oldLocation=Get-Location
function Read-Inputs {
    $result=[ordered]@{}
    $files=@(Get-ChildItem -LiteralPath (Join-Path $repo 'src') -Filter '*.rs' -File -Recurse)+@((Get-Item -LiteralPath (Join-Path $repo 'Cargo.toml')),(Get-Item -LiteralPath (Join-Path $repo 'Cargo.lock')))
    # These are embedded by include_bytes!/include_str!, so they are build inputs too.
    foreach($embedded in @('assets/icon/ada_16.png','assets/icon/ada_32.png','assets/waving_hand_96.png','docs/design/call-capsule23/tokens.json')){
        $files+=Get-Item -LiteralPath (Join-Path $repo $embedded)
    }
    foreach($file in $files | Sort-Object FullName){
        $relative=[IO.Path]::GetRelativePath($repo,$file.FullName).Replace('\','/')
        $result[$relative]=(Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    return $result
}
try {
    foreach($name in @('tmp','roaming','local')){New-Item -ItemType Directory -Force -Path (Join-Path $evidence $name) | Out-Null}
    $env:CARGO_TARGET_DIR=[IO.Path]::GetFullPath($TargetDirectory)
    if($CargoCache){$env:CARGO_HOME=[IO.Path]::GetFullPath($CargoCache)}
    $cargo='cargo'
    if($RustToolchainRoot){
        $cargo=Join-Path $RustToolchainRoot 'bin\cargo.exe'
        $env:RUSTC=Join-Path $RustToolchainRoot 'bin\rustc.exe'
        $selfContained=Join-Path $RustToolchainRoot 'lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained'
        $env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=Join-Path $selfContained 'x86_64-w64-mingw32-gcc.exe'
        $env:PATH=(Join-Path $RustToolchainRoot 'bin')+';'+$selfContained+';'+$env:PATH
    }
    if($NativeToolsRoot){
        $env:CC_x86_64_pc_windows_gnu=Join-Path $NativeToolsRoot 'x86_64-w64-mingw32-clang.exe'
        $env:AR_x86_64_pc_windows_gnu=Join-Path $NativeToolsRoot 'x86_64-w64-mingw32-ar.exe'
        $env:RUSTFLAGS='-C dlltool='+(Join-Path $NativeToolsRoot 'llvm-dlltool.exe')
    }
    $env:TEMP=Join-Path $evidence 'tmp';$env:TMP=$env:TEMP
    $env:APPDATA=Join-Path $evidence 'roaming';$env:LOCALAPPDATA=Join-Path $evidence 'local'
    Set-Location -LiteralPath $repo
    $before=Read-Inputs
    $snapshot=$before | ConvertTo-Json -Depth 5 -Compress
    $before | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $evidence 'build-input-snapshot.json')
    if($Checks -in @('test','all')){
        & $cargo test --locked --offline 2>&1 | Tee-Object -FilePath (Join-Path $evidence 'unit-tests.log')
        if($LASTEXITCODE -ne 0){throw 'Unit tests failed'}
    }
    if($Checks -eq 'debug'){
        & $cargo build --locked --offline 2>&1 | Tee-Object -FilePath (Join-Path $evidence 'debug-build.log')
        if($LASTEXITCODE -ne 0){throw 'Debug build failed'}
    }
    if($Checks -in @('release','all')){
        & $cargo build --release --locked --offline 2>&1 | Tee-Object -FilePath (Join-Path $evidence 'release-build.log')
        if($LASTEXITCODE -ne 0){throw 'Release build failed'}
    }
    $after=Read-Inputs
    if(($after | ConvertTo-Json -Depth 5 -Compress) -ne $snapshot){throw 'Build inputs changed during validation; rerun after freeze'}
    $binary=Join-Path $env:CARGO_TARGET_DIR $(if($Checks -eq 'debug'){'debug\notchlite.exe'}else{'release\notchlite.exe'})
    $report=[ordered]@{checks=$Checks;inputs=$after;audioCapture=$false;desktopAutomation=$false;normalAppStarted=$false}
    if($Checks -in @('debug','release','all')){
        $report['binary']=[ordered]@{sha256=(Get-FileHash -LiteralPath $binary).Hash.ToLowerInvariant();bytes=(Get-Item -LiteralPath $binary).Length}
    }
    $report | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $evidence 'VALIDATION.json')
    Write-Output 'Loop validation passed on unchanged source inputs; no normal app or capture started.'
} finally {
    Set-Location -LiteralPath $oldLocation
    foreach($name in $environmentNames){[Environment]::SetEnvironmentVariable($name,$previous[$name],'Process')}
}
