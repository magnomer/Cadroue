using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using Clipboard = System.Windows.Clipboard;

namespace Cadroue.Capsule;

public sealed class LDoormanEntrance
{
    private LDoormanEntrance()
    {
    }

    public static LDoormanEntrance LDoormanEntranceCreate() => new();

    public LDoormanReply LDoormanEntranceShow(string lDoormanFile, string lDoormanFolder) =>
        LDoormanReplyBuild(LDoormanFileShow(lDoormanFile, lDoormanFolder));

    public LDoormanReply LDoormanFileShow(string lDoormanFile) =>
        LDoormanReplyBuild(LDoormanFileShow(lDoormanFile, null));

    public LDoormanReply LDoormanEntranceStart(string lDoormanTarget) =>
        LDoormanReplyBuild(LDoormanTargetStart(lDoormanTarget));

    private static LDoormanReply LDoormanReplyBuild(string? lDoormanFault) =>
        lDoormanFault is null ? new LDoormanReply(true, "") : new LDoormanReply(false, lDoormanFault);

    public LDoormanReply LDoormanEntranceCopy(string lDoormanBody)
    {
        try
        {
            Clipboard.SetText(lDoormanBody);
            return new LDoormanReply(true, "");
        }
        catch (COMException lDoormanFault)
        {
            return new LDoormanReply(false, lDoormanFault.Message);
        }
    }

    private static string? LDoormanFolderOpen(string lDoormanFolder)
    {
        if (!Directory.Exists(lDoormanFolder))
        {
            return "The folder could not be opened: it is not an existing folder.";
        }

        return LDoormanTargetStart(lDoormanFolder);
    }

    private static string? LDoormanFileShow(string lDoormanFile, string? lDoormanFolder)
    {
        try
        {
            if (File.Exists(lDoormanFile))
            {
                using Process? lDoormanShell = Process.Start(new ProcessStartInfo("explorer.exe")
                {
                    Arguments = $"/select,\"{lDoormanFile}\"",
                    UseShellExecute = true,
                });
                return null;
            }

            if (lDoormanFolder is null)
            {
                return "The file could not be found. Check its location and try again.";
            }
            Directory.CreateDirectory(lDoormanFolder);
        }
        catch (Exception lDoormanFault)
            when (lDoormanFault is Win32Exception or InvalidOperationException or ArgumentException
                or IOException or UnauthorizedAccessException or NotSupportedException)
        {
            return lDoormanFault.Message;
        }

        return LDoormanFolderOpen(lDoormanFolder);
    }

    private static string? LDoormanTargetStart(string lDoormanTarget)
    {
        try
        {
            using Process? lDoormanShell = Process.Start(
                new ProcessStartInfo(lDoormanTarget) { UseShellExecute = true });
            return null;
        }
        catch (Exception lDoormanFault)
            when (lDoormanFault is Win32Exception or InvalidOperationException or ArgumentException)
        {
            return lDoormanFault.Message;
        }
    }
}
