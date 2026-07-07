@echo off
setlocal enabledelayedexpansion

echo ============================================
echo   InboxOrganizer - Install Context Menu
echo ============================================
echo.

:: Check for administrator privileges
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Please run this script as Administrator.
    echo        Right-click install.bat ^> "Run as administrator"
    echo.
    pause
    exit /b 1
)

:: Determine the directory containing this script
set "SCRIPT_DIR=%~dp0"
set "EXE_PATH=%SCRIPT_DIR%InboxOrganizer.exe"

:: Check if the exe exists
if not exist "%EXE_PATH%" (
    echo [ERROR] InboxOrganizer.exe not found in this directory.
    echo        Run "cargo build --release" first, then copy the exe here.
    echo.
    pause
    exit /b 1
)

:: Add registry entries for right-click menu
echo [1/2] Registering menu item...
reg add "HKCR\Directory\shell\InboxOrganizer" /ve /t REG_SZ /d "整理 Inbox" /f >nul
if %errorlevel% neq 0 (
    echo [ERROR] Failed to register menu display name.
    pause
    exit /b 1
)

echo [2/2] Registering command...
reg add "HKCR\Directory\shell\InboxOrganizer\command" /ve /t REG_SZ /d "\"%EXE_PATH%\" \"%%V\"" /f >nul
if %errorlevel% neq 0 (
    echo [ERROR] Failed to register command.
    pause
    exit /b 1
)

echo.
echo [SUCCESS] Installation complete!
echo.
echo Right-click any folder in Explorer and select "整理 Inbox".
echo.
pause
