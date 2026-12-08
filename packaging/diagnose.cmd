@echo off
"%~dp0..\DeskTram.exe" --diagnose
start "" notepad "%LOCALAPPDATA%\DeskTram\diagnose.txt"
