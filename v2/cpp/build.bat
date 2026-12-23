@echo off
setlocal

if "%~1"=="" (
  echo usage: build.bat path\to\file.cpp
  exit /b 1
)

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" (
  echo vswhere.exe not found. Install Visual Studio 2017 or later with the "Desktop development with C++" workload.
  exit /b 1
)

set "VSINSTALL="
for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%i"
if not defined VSINSTALL (
  echo No Visual Studio installation with the MSVC x64 toolset was found.
  exit /b 1
)

set "VCVARS=%VSINSTALL%\VC\Auxiliary\Build\vcvars64.bat"
if not exist "%VCVARS%" (
  echo vcvars64.bat not found under "%VSINSTALL%".
  exit /b 1
)

if not defined SERAPLOT_TARGET_DIR if exist "%~dp0..\..\target\release\seraplot.dll" set "SERAPLOT_TARGET_DIR=%~dp0..\..\target\release"
if not defined SERAPLOT_TARGET_DIR set "SERAPLOT_TARGET_DIR=%~dp0..\src\target\release"
if not exist "%SERAPLOT_TARGET_DIR%\seraplot.dll" (
  echo seraplot.dll not found in "%SERAPLOT_TARGET_DIR%".
  echo Build it first with: cargo build --release --features ffi
  echo or set SERAPLOT_TARGET_DIR to the folder that contains seraplot.dll.
  exit /b 1
)

set "PATH=%PATH%;%ProgramFiles(x86)%\Microsoft Visual Studio\Installer"
call "%VCVARS%" >nul
if not exist "%~dp0lib" mkdir "%~dp0lib"
if not exist "%~dp0build" mkdir "%~dp0build"
copy /y "%SERAPLOT_TARGET_DIR%\seraplot.dll" "%~dp0lib\seraplot.dll" >nul
copy /y "%SERAPLOT_TARGET_DIR%\seraplot.dll.lib" "%~dp0lib\seraplot.dll.lib" >nul
cl /nologo /EHsc /std:c++17 /I "%~dp0include" "%~1" /Fo"%~dp0build/" /link "%~dp0lib\seraplot.dll.lib" /OUT:"%~dp0build\%~n1.exe"
if errorlevel 1 exit /b 1
copy /y "%~dp0lib\seraplot.dll" "%~dp0build\seraplot.dll" >nul
endlocal
