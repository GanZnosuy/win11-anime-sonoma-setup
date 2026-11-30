Set WshShell = CreateObject("WScript.Shell")
ModDir = "c:\Users\vuong\OneDrive\Desktop\CAIDATHETTHONG\freecode\antigravity-custom-theme-mod"
WshShell.CurrentDirectory = ModDir

' 1. Ensure Theme Daemon & Web Studio are started silently (they self-guard against duplicates)
WshShell.Run "wscript.exe """ & ModDir & "\silent-start.vbs""", 0, False
WshShell.Run "wscript.exe """ & ModDir & "\silent-studio.vbs""", 0, False

' 2. Forward any CLI arguments passed to shortcut + enforce CDP 9222
ExtraArgs = ""
For Each arg In WScript.Arguments
    ExtraArgs = ExtraArgs & " """ & Replace(arg, """", """""") & """"
Next

WshShell.Run """C:\Users\vuong\AppData\Local\Programs\antigravity\Antigravity.exe"" --remote-debugging-port=9222" & ExtraArgs, 1, False
