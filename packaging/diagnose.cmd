@echo off
"%~dp0DeskTram.exe" --diagnose
start "" notepad "%LOCALAPPDATA%\DeskTram\diagnose.txt"
