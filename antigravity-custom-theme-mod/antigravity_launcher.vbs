Set Fso = CreateObject("Scripting.FileSystemObject")
Set WshShell = CreateObject("WScript.Shell")
ModDir = Fso.GetParentFolderName(WScript.ScriptFullName)
WshShell.CurrentDirectory = ModDir

WshShell.Run "wscript.exe """ & ModDir & "\silent-start.vbs""", 0, False
WshShell.Run "wscript.exe """ & ModDir & "\silent-studio.vbs""", 0, False

ExtraArgs = ""
For Each arg In WScript.Arguments
    ExtraArgs = ExtraArgs & " """ & Replace(arg, """", """""") & """"
Next

AntigravityExe = WshShell.ExpandEnvironmentStrings("%LOCALAPPDATA%\Programs\antigravity\Antigravity.exe")
WshShell.Run """" & AntigravityExe & """ --remote-debugging-port=9222" & ExtraArgs, 1, False
