@echo off
REM ============================================================
REM  PowerDesk - One-Click Build Script
REM  Builds the Rust application and copies .exe to root
REM ============================================================

echo.
echo  ========================================
echo   ⚡ PowerDesk Build Script
echo  ========================================
echo.

REM Check if Rust is installed
where rustc >nul 2>nul
if %ERRORLEVEL% neq 0 (
    echo [ERROR] Rust is not installed!
    echo.
    echo Install Rust from: https://rustup.rs
    echo.
    echo Or run this in PowerShell:
    echo   irm https://rustup.rs -UseBasicParsing ^| iex
    echo.
    pause
    exit /b 1
)

echo [1/4] Checking Rust installation...
rustc --version
echo.

echo [2/4] Building PowerDesk (release mode)...
echo       This may take a few minutes on first build...
echo.

cd powerdesk

REM Build in release mode
cargo build --release

if %ERRORLEVEL% neq 0 (
    echo.
    echo [ERROR] Build failed! Check the error messages above.
    echo.
    echo Common fixes:
    echo   - Install Visual Studio Build Tools with C++ workload
    echo   - Run: rustup update
    echo   - Run: cargo clean, then try again
    echo.
    pause
    exit /b 1
)

echo.
echo [3/4] Build successful!
echo.

REM Copy .exe to project root for easy access
if exist "target\release\powerdesk.exe" (
    copy "target\release\powerdesk.exe" "..\PowerDesk.exe" >nul
    echo [4/4] Copied to: .\PowerDesk.exe
    echo.
    echo  ========================================
    echo   ✅ BUILD COMPLETE!
    echo  ========================================
    echo.
    echo  Run PowerDesk:
    echo    .\PowerDesk.exe
    echo.
    echo  Or double-click PowerDesk.exe in this folder.
    echo.
) else (
    echo [ERROR] powerdesk.exe not found in target\release\
    pause
    exit /b 1
)

cd ..
pause
