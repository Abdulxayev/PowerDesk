#Requires -Version 5.1
<#
.SYNOPSIS
    PowerDesk Installer - Downloads and installs PowerDesk

.DESCRIPTION
    This script downloads the latest PowerDesk release from GitHub
    and installs it to the user's system.

.EXAMPLE
    irm https://raw.githubusercontent.com/Abdulxayev/PowerDesk/main/install.ps1 | iex
#>

$ErrorActionPreference = "Stop"

# Configuration
$AppName = "PowerDesk"
$RepoOwner = "Abdulxayev"
$RepoName = "PowerDesk"
$InstallDir = "$env:LOCALAPPDATA\Programs\PowerDesk"
$DesktopShortcut = "$env:USERPROFILE\Desktop\PowerDesk.lnk"
$StartMenuShortcut = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\PowerDesk.lnk"

Write-Host ""
Write-Host "  ========================================" -ForegroundColor Cyan
Write-Host "   ⚡ PowerDesk Installer" -ForegroundColor Cyan
Write-Host "  ========================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: Check if already installed
if (Test-Path "$InstallDir\PowerDesk.exe") {
    Write-Host "[INFO] PowerDesk is already installed at: $InstallDir" -ForegroundColor Yellow
    $update = Read-Host "Do you want to update? (y/n)"
    if ($update -ne "y") {
        Write-Host "Installation cancelled." -ForegroundColor Yellow
        exit 0
    }
}

# Step 2: Create install directory
Write-Host "[1/5] Creating install directory..." -ForegroundColor Green
if (-not (Test-Path $InstallDir)) {
    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
}
Write-Host "      Install path: $InstallDir" -ForegroundColor Gray

# Step 3: Download latest release
Write-Host "[2/5] Fetching latest release info..." -ForegroundColor Green
try {
    $releaseUrl = "https://api.github.com/repos/$RepoOwner/$RepoName/releases/latest"
    $release = Invoke-RestMethod -Uri $releaseUrl -Headers @{ "User-Agent" = "PowerDesk-Installer" }
    $version = $release.tag_name
    Write-Host "      Latest version: $version" -ForegroundColor Gray
} catch {
    Write-Host "[ERROR] Could not fetch release info. Using 'latest' tag." -ForegroundColor Yellow
    $version = "latest"
}

# Step 4: Download the .exe
Write-Host "[3/5] Downloading PowerDesk.exe..." -ForegroundColor Green
$downloadUrl = "https://github.com/$RepoOwner/$RepoName/releases/download/$version/PowerDesk-x86_64-windows.exe"
$exePath = "$InstallDir\PowerDesk.exe"

try {
    # Try the specific version first
    Invoke-WebRequest -Uri $downloadUrl -OutFile $exePath -UseBasicParsing
} catch {
    # Fallback: try downloading the artifact directly
    Write-Host "      Trying alternative download..." -ForegroundColor Yellow
    $downloadUrl = "https://github.com/$RepoOwner/$RepoName/releases/latest/download/PowerDesk-x86_64-windows.exe"
    try {
        Invoke-WebRequest -Uri $downloadUrl -OutFile $exePath -UseBasicParsing
    } catch {
        Write-Host "[ERROR] Download failed!" -ForegroundColor Red
        Write-Host ""
        Write-Host "Please download manually from:" -ForegroundColor Yellow
        Write-Host "  https://github.com/$RepoOwner/$RepoName/releases" -ForegroundColor Cyan
        Write-Host ""
        exit 1
    }
}

$fileSize = (Get-Item $exePath).Length / 1MB
Write-Host "      Downloaded: $([math]::Round($fileSize, 2)) MB" -ForegroundColor Gray

# Step 5: Create shortcuts
Write-Host "[4/5] Creating shortcuts..." -ForegroundColor Green

# Desktop shortcut
$WshShell = New-Object -ComObject WScript.Shell
$shortcut = $WshShell.CreateShortcut($DesktopShortcut)
$shortcut.TargetPath = $exePath
$shortcut.WorkingDirectory = $InstallDir
$shortcut.Description = "PowerDesk - All-in-One Productivity Suite"
$shortcut.Save()
Write-Host "      Desktop shortcut created" -ForegroundColor Gray

# Start Menu shortcut
$shortcut = $WshShell.CreateShortcut($StartMenuShortcut)
$shortcut.TargetPath = $exePath
$shortcut.WorkingDirectory = $InstallDir
$shortcut.Description = "PowerDesk - All-in-One Productivity Suite"
$shortcut.Save()
Write-Host "      Start Menu shortcut created" -ForegroundColor Gray

# Add to PATH (optional)
Write-Host "[5/5] Adding to PATH..." -ForegroundColor Green
$currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($currentPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$currentPath;$InstallDir", "User")
    Write-Host "      Added to user PATH" -ForegroundColor Gray
} else {
    Write-Host "      Already in PATH" -ForegroundColor Gray
}

# Done!
Write-Host ""
Write-Host "  ========================================" -ForegroundColor Green
Write-Host "   ✅ Installation Complete!" -ForegroundColor Green
Write-Host "  ========================================" -ForegroundColor Green
Write-Host ""
Write-Host "  PowerDesk has been installed to:" -ForegroundColor White
Write-Host "    $InstallDir" -ForegroundColor Cyan
Write-Host ""
Write-Host "  Shortcuts created:" -ForegroundColor White
Write-Host "    • Desktop" -ForegroundColor Gray
Write-Host "    • Start Menu" -ForegroundColor Gray
Write-Host ""
Write-Host "  Quick start:" -ForegroundColor White
Write-Host "    • Double-click desktop icon" -ForegroundColor Gray
Write-Host "    • Or run: PowerDesk" -ForegroundColor Gray
Write-Host "    • Or press: Alt+Space" -ForegroundColor Gray
Write-Host ""

# Ask to launch
$launch = Read-Host "Launch PowerDesk now? (y/n)"
if ($launch -eq "y") {
    Start-Process $exePath
}

Write-Host ""
Write-Host "  Thank you for installing PowerDesk! 🦀" -ForegroundColor Yellow
Write-Host "  https://github.com/$RepoOwner/$RepoName" -ForegroundColor Cyan
Write-Host ""
