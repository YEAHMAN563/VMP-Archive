[CmdletBinding()]
param(
    [string[]]$Configuration,
    [string[]]$Platform,
    [string]$MSBuild,
    [string]$LogDirectory = (Join-Path ([IO.Path]::GetTempPath()) "vmprotect-build-$([Guid]::NewGuid().ToString('N'))")
)

$ErrorActionPreference = 'Stop'
$solution = Join-Path $PSScriptRoot 'vmprotect.sln'

if (!$MSBuild) {
    $locator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $locator) {
        $MSBuild = & $locator -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find 'MSBuild\Current\Bin\MSBuild.exe' |
            Select-Object -First 1
    }
}
if (!$MSBuild -or !(Test-Path -LiteralPath $MSBuild -PathType Leaf)) {
    throw 'Install Visual Studio with Desktop development with C++, or supply the MSBuild.exe path using -MSBuild.'
}

$solutionText = Get-Content -LiteralPath $solution -Raw
$section = [regex]::Match($solutionText, '(?ms)GlobalSection\(SolutionConfigurationPlatforms\) = preSolution\s*(.*?)\s*EndGlobalSection')
$configurations = [regex]::Matches($section.Groups[1].Value, '(?m)^\s*([^|\r\n]+)\|([^=\r\n]+) =')
$selected = @(foreach ($mapping in $configurations) {
    $name = $mapping.Groups[1].Value.Trim()
    $architecture = $mapping.Groups[2].Value.Trim()
    if ((!$Configuration -or $name -in $Configuration) -and (!$Platform -or $architecture -in $Platform)) {
        [pscustomobject]@{ Configuration = $name; Platform = $architecture }
    }
})
if (!$selected.Count) { throw 'No solution configurations match the requested filters.' }

$logs = (New-Item -ItemType Directory -Force -Path $LogDirectory).FullName
$failed = 0
Write-Host "Build logs are in $logs"
foreach ($build in $selected) {
    $name = $build.Configuration
    $architecture = $build.Platform
    $log = Join-Path $logs "$name-$architecture.log"
    & $MSBuild $solution /restore "/p:Configuration=$name" "/p:Platform=$architecture" /m /nologo /v:minimal *> $log
    if ($LASTEXITCODE -eq 0) {
        Write-Host "PASS $name | $architecture"
    } else {
        $failed++
        Write-Host "FAIL $name | $architecture"
        Select-String -LiteralPath $log -Pattern 'error |fatal error' | Select-Object -First 4 | ForEach-Object { Write-Host $_.Line }
    }
}
Write-Host "$($selected.Count - $failed) of $($selected.Count) builds passed."
if ($failed) { exit 1 }
