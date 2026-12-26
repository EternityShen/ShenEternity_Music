#Requires -Version 5.1
<#
.SYNOPSIS
    ShenEternityMusic Windows 安装包打包脚本 (Inno Setup 6)
.DESCRIPTION
    编译 release 版本，调用 Inno Setup 生成 setup.exe 安装包。
.PARAMETER Version
    安装包版本号，默认读取 crates/shen_eternity_music/Cargo.toml 中的 version。
.PARAMETER InstallInnoSetup
    若未安装 Inno Setup，尝试通过 winget 自动安装。
.EXAMPLE
    .\scripts\package_windows.ps1
    .\scripts\package_windows.ps1 0.2.0
    .\scripts\package_windows.ps1 -InstallInnoSetup
#>
param(
    [string]$Version = "",
    [switch]$InstallInnoSetup
)

$ErrorActionPreference = "Stop"
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectDir = Split-Path -Parent $ScriptDir
$CrateName = "shen_eternity_music"
$IssPath = Join-Path $ScriptDir "package_windows.iss"
$IcoPath = Join-Path $ProjectDir "crates\$CrateName\assets\icon.ico"
$ExePath = Join-Path $ProjectDir "target\release\$CrateName.exe"

function Write-Step { param([string]$Text) Write-Host "[*] $Text" -ForegroundColor Cyan }
function Write-Ok   { param([string]$Text) Write-Host "[OK] $Text" -ForegroundColor Green }
function Write-Err  { param([string]$Text) Write-Host "[ERR] $Text" -ForegroundColor Red }

function Find-InnoSetupCompiler {
    $cmd = Get-Command iscc.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }

    $roots = @(
        "${env:ProgramFiles(x86)}",
        "$env:ProgramFiles",
        "$env:LOCALAPPDATA\Programs"
    )
    $candidates = @()
    foreach ($root in $roots) {
        if (-not $root) { continue }
        foreach ($ver in @("Inno Setup 6", "Inno Setup 7", "Inno Setup 5")) {
            $candidates += Join-Path $root "$ver\ISCC.exe"
        }
    }

    # 从注册表卸载项读取实际安装位置（兼容自定义安装目录）
    $uninstallRoots = @(
        "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        "HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"
    )
    foreach ($ur in $uninstallRoots) {
        Get-ChildItem $ur -ErrorAction SilentlyContinue | ForEach-Object {
            $props = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
            if ($props.DisplayName -like "Inno Setup*") {
                $loc = $props.InstallLocation
                if ($loc) {
                    $candidates += Join-Path $loc.TrimEnd('\') "ISCC.exe"
                    $candidates += Join-Path $loc.TrimEnd('\') "Compilers\ISCC.exe"
                }
            }
        }
    }

    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) { return $c }
    }
    return $null
}

# [1/6] 确定版本号
if ([string]::IsNullOrWhiteSpace($Version)) {
    $crateToml = Join-Path $ProjectDir "crates\$CrateName\Cargo.toml"
    $match = Select-String -Path $crateToml -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
    if (-not $match) { throw "无法从 $crateToml 读取版本号" }
    $Version = $match.Matches[0].Groups[1].Value
}

Write-Host "============================================================="
Write-Host "  ShenEternityMusic Windows 安装包打包脚本"
Write-Host "  版本: $Version"
Write-Host "============================================================="

# [2/6] 检查 cargo
Write-Step "检查 cargo..."
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "未找到 cargo，请先安装 Rust 工具链"
}
Write-Ok "cargo 已就绪"

# [3/6] 检查 Inno Setup
Write-Step "检查 Inno Setup..."
$Iscc = Find-InnoSetupCompiler
if (-not $Iscc -and $InstallInnoSetup) {
    Write-Step "正在通过 winget 安装 Inno Setup..."
    winget install --id JRSoftware.InnoSetup -e --silent --accept-source-agreements --accept-package-agreements
    if ($LASTEXITCODE -ne 0) { throw "winget 安装 Inno Setup 失败" }
    $machinePath = [Environment]::GetEnvironmentVariable("Path", "Machine")
    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $env:Path = "$machinePath;$userPath"
    $Iscc = Find-InnoSetupCompiler
}
if (-not $Iscc) {
    Write-Err "未找到 Inno Setup 编译器 (ISCC.exe)。"
    Write-Host "安装方式（任选其一）："
    Write-Host "  1) 重新运行本脚本并加参数: .\scripts\package_windows.ps1 -InstallInnoSetup"
    Write-Host "  2) 手动安装: winget install JRSoftware.InnoSetup"
    Write-Host "  3) 官网下载: https://jrsoftware.org/isdl.php"
    exit 1
}
Write-Ok "Inno Setup: $Iscc"

# [4/6] 编译 release 版本
Write-Step "编译 release 版本..."
Push-Location $ProjectDir
try {
    & cargo build --release -p $CrateName
    if ($LASTEXITCODE -ne 0) { throw "cargo build 失败" }
} finally {
    Pop-Location
}
if (-not (Test-Path $ExePath)) { throw "未找到编译产物: $ExePath" }
Write-Ok "已生成 $ExePath"

# [5/6] 检查安装程序图标
if (-not (Test-Path $IcoPath)) { throw "未找到安装图标: $IcoPath" }

# [6/6] 检测简体中文语言包（官方安装包不含，需自行放入 Languages 目录）
$issDir = Split-Path -Parent $Iscc
$zhIsl = Join-Path $issDir "Languages\ChineseSimplified.isl"
$isccArgs = @("/DAppVersion=$Version")
if (Test-Path $zhIsl) {
    $isccArgs += "/DChineseLang=1"
} else {
    Write-Step "未找到简体中文语言包，将仅使用英文安装界面"
}

Write-Step "正在生成安装包..."
Push-Location $ProjectDir
try {
    & $Iscc @isccArgs $IssPath
    if ($LASTEXITCODE -ne 0) { throw "Inno Setup 编译失败，退出码 $LASTEXITCODE" }
} finally {
    Pop-Location
}

$SetupName = "ShenEternityMusic_${Version}_win64_setup.exe"
$SetupPath = Join-Path $ProjectDir $SetupName
if (-not (Test-Path $SetupPath)) { throw "未找到生成的安装包: $SetupPath" }
$sizeMB = [math]::Round((Get-Item $SetupPath).Length / 1MB, 2)

Write-Host "============================================================="
Write-Ok "打包完成！"
Write-Host "  安装包路径: $SetupPath"
Write-Host "  文件大小:   $sizeMB MB"
Write-Host "============================================================="
