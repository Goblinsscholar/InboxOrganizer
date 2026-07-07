@echo off
setlocal enabledelayedexpansion

echo ============================================
echo   InboxOrganizer - Uninstall Context Menu
echo ============================================
echo.

:: Check for administrator privileges
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] Please run this script as Administrator.
    echo        Right-click uninstall.bat ^> "Run as administrator"
    echo.
    pause
    exit /b 1
)

:: Remove registry entries
echo [1/1] Removing context menu registry keys...
reg delete "HKCR\Directory\shell\InboxOrganizer" /f >nul 2>&1

if %errorlevel% neq 0 (
    echo [INFO] Context menu not found. It may not be installed.
) else (
    echo [SUCCESS] Context menu removed successfully.
)

echo.
echo Uninstall complete.
echo.
pause
