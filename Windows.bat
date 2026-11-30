@echo off
setlocal
chcp 65001 >nul
set PYTHONUTF8=1
cd /d "%~dp0"

rem Find Python 3: the "py" launcher first, then "python".
set "PY="
where py >nul 2>&1 && set "PY=py -3"
if not defined PY (
  where python >nul 2>&1 && set "PY=python"
)
if not defined PY (
  echo Error: Python 3.10+ not found. Install it from https://www.python.org/downloads/ and tick "Add python.exe to PATH".
  pause
  exit /b 1
)

rem The only dependency on Windows is windows-curses, installed once.
%PY% -c "import curses" >nul 2>&1
if errorlevel 1 (
  echo Installing windows-curses ^(one time^)...
  %PY% -m pip install --user --quiet windows-curses
  if errorlevel 1 (
    echo Error: could not install windows-curses. Check your internet connection.
    pause
    exit /b 1
  )
)

%PY% "%~dp0tracker.py" %*
set "CODE=%errorlevel%"
if not "%CODE%"=="0" if not "%CODE%"=="130" pause
exit /b %CODE%
