Set Fso = CreateObject("Scripting.FileSystemObject")
Set WshShell = CreateObject("WScript.Shell")
ModDir = Fso.GetParentFolderName(WScript.ScriptFullName)
WshShell.CurrentDirectory = ModDir

WshShell.Run "wscript.exe """ & ModDir & "\silent-start.vbs""", 0, False
WshShell.Run "wscript.exe """ & ModDir & "\silent-studio.vbs""", 0, False
WScript.Sleep 1200

ChromeExe = "C:\Program Files\Google\Chrome\Application\chrome.exe"
WshShell.Run """" & ChromeExe & """ --app=http://127.0.0.1:8765 --window-size=1420,900", 1, False
