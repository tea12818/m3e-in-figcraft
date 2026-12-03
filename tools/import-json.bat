@echo off
rem Double-click: pick an m3e Canvas project JSON, compress it into a share link,
rem and put that link on the clipboard for FigCraft's import field.
rem   tools\import-json.bat                     (file picker)
rem   tools\import-json.bat samples\pantry.m3e.json
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0import-json.ps1" %*
if "%~1"=="" pause
