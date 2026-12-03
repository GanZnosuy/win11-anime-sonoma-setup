Set fso = CreateObject("Scripting.FileSystemObject")
Set sh = CreateObject("WScript.Shell")
baseDir = sh.ExpandEnvironmentStrings("%LOCALAPPDATA%\Programs\Zalo")
bestExe = ""
bestVer = ""

Function CompareVer(a, b)
    pa = Split(a, ".")
    pb = Split(b, ".")
    n = UBound(pa)
    If UBound(pb) > n Then n = UBound(pb)
    For i = 0 To n
        va = 0: vb = 0
        If i <= UBound(pa) Then
            If IsNumeric(pa(i)) Then va = CLng(pa(i))
        End If
        If i <= UBound(pb) Then
            If IsNumeric(pb(i)) Then vb = CLng(pb(i))
        End If
        If va > vb Then CompareVer = 1 : Exit Function
        If va < vb Then CompareVer = -1 : Exit Function
    Next
    CompareVer = 0
End Function

If fso.FolderExists(baseDir) Then
    For Each subFolder In fso.GetFolder(baseDir).SubFolders
        nm = subFolder.Name
        If LCase(Left(nm, 5)) = "zalo-" Then
            cand = fso.BuildPath(subFolder.Path, "Zalo.exe")
            If fso.FileExists(cand) Then
                ver = Mid(nm, 6)
                If bestExe = "" Or CompareVer(ver, bestVer) > 0 Then
                    bestExe = cand
                    bestVer = ver
                End If
            End If
        End If
    Next
    If bestExe = "" Then
        fallbackExe = fso.BuildPath(baseDir, "Zalo.exe")
        If fso.FileExists(fallbackExe) Then bestExe = fallbackExe
    End If
End If

If bestExe <> "" Then
    sh.CurrentDirectory = fso.GetParentFolderName(bestExe)
    sh.Run """" & bestExe & """ --remote-debugging-port=9224 --remote-allow-origins=*", 1, False
End If
