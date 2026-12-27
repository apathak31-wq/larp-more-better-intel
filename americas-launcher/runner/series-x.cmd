@echo off
rem Larp More Better Intel - Americas Launcher (Series X)
setlocal
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch.ps1"
set "RC=%ERRORLEVEL%"
echo exit %RC%
pause
endlocal & exit /b %RC%
