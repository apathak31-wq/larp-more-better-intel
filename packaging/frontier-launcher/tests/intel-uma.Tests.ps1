using namespace System.Management.Automation.Language

param([string]$LauncherRoot = (Split-Path -Parent $PSScriptRoot))

$ErrorActionPreference = 'Stop'

$tokens = $null
$errors = $null
$script = Join-Path (Join-Path $LauncherRoot 'bin') 'launch.ps1'
$ast = [Parser]::ParseFile($script, [ref]$tokens, [ref]$errors)
if ($errors.Count) { throw ($errors -join [Environment]::NewLine) }

function Get-TestFunction($Ast, [string]$Name) {
    $definition = $Ast.Find({ param($node) $node -is [FunctionDefinitionAst] -and $node.Name -eq $Name }, $false)
    if (-not $definition) { throw "Missing launcher function $Name" }
    [scriptblock]::Create($definition.Extent.Text)
}

. (Get-TestFunction $ast 'Test-IntelAdapter')
. (Get-TestFunction $ast 'Apply-IntelUmaRuntimeDefaults')

function Assert-Equal($Expected, $Actual) {
    if ($Expected -cne $Actual) { throw "Expected [$Expected], got [$Actual]" }
}

function Test-Case([string]$Name, [scriptblock]$Body) {
    & $Body
    Write-Host "PASS $Name"
    $script:passed++
}

$script:passed = 0

Test-Case 'Test-IntelAdapter gating recognizes Intel names and VEN_8086 only' {
    Assert-Equal $true (Test-IntelAdapter 'Intel(R) UHD Graphics 620' '')
    Assert-Equal $true (Test-IntelAdapter '' 'PCI\VEN_8086&DEV_5917')
    Assert-Equal $true (Test-IntelAdapter 'Intel(R) Arc(TM) A770 Graphics' '')
    Assert-Equal $false (Test-IntelAdapter 'NVIDIA GeForce RTX 4060' 'PCI\VEN_10DE&DEV_2882')
    Assert-Equal $false (Test-IntelAdapter 'AMD Radeon RX 7800 XT' 'PCI\VEN_1002&DEV_3CED')
    Assert-Equal $false (Test-IntelAdapter '' '')
}

Test-Case 'UHD 620 16 GiB no-VRAM gets the ~12 GiB low-RAM defaults' {
    $defaults = [ordered]@{}
    $adapter = [pscustomobject]@{ Name = 'Intel(R) UHD Graphics 620'; DeviceId = 'PCI\VEN_8086&DEV_5917'; VramMb = 0 }
    Remove-Item Env:LARP_INTEL_UMA_PROFILE, Env:LARP_INTEL_UMA_SKIP_GRAPHICS -ErrorAction SilentlyContinue
    Apply-IntelUmaRuntimeDefaults $defaults $adapter 16384
    Assert-Equal 'essential' $defaults['LARP_PREWARM_TIER']
    Assert-Equal '2' $defaults['LARP_PRELOAD_THREADS']
    Assert-Equal '0' $defaults['LARP_INFLATE_CACHE_MB']
    Assert-Equal '64' $defaults['LARP_KEPT_MIPS_MB']
    Assert-Equal '1' $defaults['LARP_RAM_TRIM']
    Assert-Equal '10' $defaults['MIMALLOC_PURGE_DELAY']
    Assert-Equal '720p' $defaults['LARP_RESOLUTION']
    Assert-Equal 'fsr' $defaults['LARP_UPSCALER']
    Assert-Equal '0.333' $defaults['LARP_UPSCALER_SCALE']
    Assert-Equal '2' $defaults['LARP_TEXTURE_DETAIL']
    Assert-Equal '30' $defaults['LARP_FRAME_RATE']
}

Test-Case 'NVIDIA and AMD hosts are untouched' {
    foreach ($adapter in @(
        ([pscustomobject]@{ Name = 'NVIDIA GeForce RTX 4060'; DeviceId = 'PCI\VEN_10DE&DEV_2882'; VramMb = 8192 }),
        ([pscustomobject]@{ Name = 'AMD Radeon RX 7800 XT'; DeviceId = 'PCI\VEN_1002&DEV_3CED'; VramMb = 16384 })
    )) {
        $defaults = [ordered]@{}
        Apply-IntelUmaRuntimeDefaults $defaults $adapter 16384
        Assert-Equal 0 $defaults.Count
    }
}

Test-Case '32 GiB or discrete VRAM keeps upstream defaults unless forced' {
    $adapter = [pscustomobject]@{ Name = 'Intel(R) Arc(TM) A770 Graphics'; DeviceId = 'PCI\VEN_8086&DEV_56A0'; VramMb = 16384 }
    $defaults = [ordered]@{}
    Remove-Item Env:LARP_INTEL_UMA_PROFILE -ErrorAction SilentlyContinue
    Apply-IntelUmaRuntimeDefaults $defaults $adapter 16384
    Assert-Equal 0 $defaults.Count
    $env:LARP_INTEL_UMA_PROFILE = '1'
    Apply-IntelUmaRuntimeDefaults $defaults $adapter 32768
    Assert-Equal 'essential' $defaults['LARP_PREWARM_TIER']
    Assert-Equal 'xess' $defaults['LARP_UPSCALER']
    Remove-Item Env:LARP_INTEL_UMA_PROFILE -ErrorAction SilentlyContinue
}

Test-Case 'opt-out switch and graphics skip work' {
    $adapter = [pscustomobject]@{ Name = 'Intel(R) UHD Graphics 620'; DeviceId = 'PCI\VEN_8086&DEV_5917'; VramMb = 0 }
    $defaults = [ordered]@{}
    $env:LARP_INTEL_UMA_PROFILE = '0'
    Apply-IntelUmaRuntimeDefaults $defaults $adapter 16384
    Assert-Equal 0 $defaults.Count
    Remove-Item Env:LARP_INTEL_UMA_PROFILE -ErrorAction SilentlyContinue
    $env:LARP_INTEL_UMA_SKIP_GRAPHICS = '1'
    Apply-IntelUmaRuntimeDefaults $defaults $adapter 16384
    Assert-Equal 'essential' $defaults['LARP_PREWARM_TIER']
    Assert-Equal $null $defaults['LARP_RESOLUTION']
    Remove-Item Env:LARP_INTEL_UMA_SKIP_GRAPHICS -ErrorAction SilentlyContinue
}

Test-Case 'Apply-IntelUmaRuntimeDefaults runs before the runtimeDefaults env loop' {
    $text = [IO.File]::ReadAllText($script)
    $apply = $text.IndexOf('Apply-IntelUmaRuntimeDefaults $runtimeDefaults')
    $loop = $text.IndexOf('foreach ($key in $runtimeDefaults.Keys)')
    if ($apply -lt 0 -or $loop -lt 0 -or $apply -gt $loop) { throw 'Intel UMA defaults must be seeded before $runtimeDefaults are applied' }
}

Write-Host "ALL PASS ($script:passed cases)"
