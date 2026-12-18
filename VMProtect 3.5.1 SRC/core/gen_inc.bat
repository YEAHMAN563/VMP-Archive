@echo off
pushd "%~1" || exit /b 1
call core\lang.bat .\
call core\version.bat .\
set "gen_inc_status=%errorlevel%"
popd
exit /b %gen_inc_status%

rem Previous code, retained for comparison.
rem call %1core\lang.bat %1
rem call %1core\version.bat %1
