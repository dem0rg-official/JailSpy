@echo off
setlocal
chcp 65001 >nul
set PYTHONUTF8=1
cd /d "%~dp0"

set "VENV_DIR=%~dp0.venv"
set "VENV_PY=%VENV_DIR%\Scripts\python.exe"
set "REQ_FILE=%~dp0requirements.txt"
set "PY_CMD="
set "PY_ARGS="

rem Fast path: project virtualenv already set up with Python 3.10+ and curses.
if exist "%VENV_PY%" (
  "%VENV_PY%" -c "import sys, curses; raise SystemExit(0 if sys.version_info >= (3, 10) else 1)" >nul 2>&1
  if not errorlevel 1 (
    set "PY_CMD=%VENV_PY%"
    goto :run
  )
)

rem Locate an existing Python 3.10+ (PATH or standard install folders).
call :find_python
if not defined PY_CMD (
  rem Try installing Python 3.12 automatically via winget (built into Windows 10/11).
  where winget >nul 2>&1
  if not errorlevel 1 (
    echo Python 3.10+ not found. Installing Python 3.12 via winget ^(one time^)...
    winget install -e --id Python.Python.3.12 --scope user --accept-package-agreements --accept-source-agreements
    call :find_python
  )
)

if not defined PY_CMD (
  echo Error: Python 3.10+ not found and automatic installation was unavailable.
  echo Install Python 3.10+ from https://www.python.org/downloads/ and tick "Add python.exe to PATH".
  pause
  exit /b 1
)

rem If the found Python already has curses, run directly without extra setup.
"%PY_CMD%" %PY_ARGS% -c "import curses" >nul 2>&1
if not errorlevel 1 goto :run

rem Prefer an isolated .venv so we never pollute global Python or fail inside another venv.
echo Setting up JailSpy environment ^(one time^)...
if not exist "%VENV_PY%" (
  "%PY_CMD%" %PY_ARGS% -m venv "%VENV_DIR%" >nul 2>&1
)
if exist "%VENV_PY%" (
  "%VENV_PY%" -m pip --version >nul 2>&1
  if errorlevel 1 "%VENV_PY%" -m ensurepip --upgrade >nul 2>&1
  echo Installing dependencies ^(windows-curses^)...
  "%VENV_PY%" -m pip install --disable-pip-version-check --quiet -r "%REQ_FILE%"
  if not errorlevel 1 (
    "%VENV_PY%" -c "import curses" >nul 2>&1
    if not errorlevel 1 (
      set "PY_CMD=%VENV_PY%"
      set "PY_ARGS="
      goto :run
    )
  )
)

rem Fallback: install into the detected Python directly.
"%PY_CMD%" %PY_ARGS% -m pip --version >nul 2>&1
if errorlevel 1 "%PY_CMD%" %PY_ARGS% -m ensurepip --upgrade >nul 2>&1
echo Installing windows-curses ^(one time^)...
"%PY_CMD%" %PY_ARGS% -m pip install --disable-pip-version-check --user --quiet -r "%REQ_FILE%" >nul 2>&1
if errorlevel 1 (
  "%PY_CMD%" %PY_ARGS% -m pip install --disable-pip-version-check --quiet -r "%REQ_FILE%"
)
"%PY_CMD%" %PY_ARGS% -c "import curses" >nul 2>&1
if errorlevel 1 (
  echo Error: could not install windows-curses. Check your internet connection and try again.
  pause
  exit /b 1
)

:run
"%PY_CMD%" %PY_ARGS% "%~dp0tracker.py" %*
set "CODE=%errorlevel%"
if not "%CODE%"=="0" if not "%CODE%"=="130" pause
exit /b %CODE%

:find_python
set "PY_CMD="
set "PY_ARGS="
call :try_python "py" "-3"
if defined PY_CMD exit /b 0
call :try_python "python" ""
if defined PY_CMD exit /b 0
if exist "%LOCALAPPDATA%\Programs\Python\Launcher\py.exe" (
  call :try_python "%LOCALAPPDATA%\Programs\Python\Launcher\py.exe" "-3"
  if defined PY_CMD exit /b 0
)
for /d %%D in ("%LOCALAPPDATA%\Programs\Python\Python3*") do (
  if exist "%%~D\python.exe" call :try_python "%%~D\python.exe" ""
)
if defined PY_CMD exit /b 0
for /d %%D in ("%ProgramFiles%\Python3*") do (
  if exist "%%~D\python.exe" call :try_python "%%~D\python.exe" ""
)
exit /b 0

:try_python
set "CAND_CMD=%~1"
set "CAND_ARGS=%~2"
"%CAND_CMD%" %CAND_ARGS% -c "import sys; raise SystemExit(0 if sys.version_info >= (3, 10) else 1)" >nul 2>&1
if not errorlevel 1 (
  set "PY_CMD=%CAND_CMD%"
  set "PY_ARGS=%CAND_ARGS%"
)
exit /b 0
