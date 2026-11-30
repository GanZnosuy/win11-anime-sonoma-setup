Set Fso = CreateObject("Scripting.FileSystemObject")
Set WshShell = CreateObject("WScript.Shell")
ModDir = Fso.GetParentFolderName(WScript.ScriptFullName)
WshShell.CurrentDirectory = ModDir
WshShell.Run """" & ModDir & "\antigravity-theme-studio.exe"" --headless", 0, False
