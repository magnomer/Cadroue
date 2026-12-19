#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LChandlerEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LChandlerMode, nint,
        delegate* unmanaged<nint, LChandlerStatusItem*, void>, void> LChandlerStatusEntry;
    private readonly delegate* unmanaged<void*, LChandlerMode, nint,
        delegate* unmanaged<nint, byte*, nuint, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LChandlerVerdict> LChandlerFolderEntry;
    private readonly delegate* unmanaged<void*, LChandlerMode, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LChandlerVerdict> LChandlerStartEntry;

    private LChandlerEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LChandlerStatusEntry = (delegate* unmanaged<void*, LChandlerMode, nint,
            delegate* unmanaged<nint, LChandlerStatusItem*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "chandler_status_read");
        LChandlerFolderEntry = (delegate* unmanaged<void*, LChandlerMode, nint,
            delegate* unmanaged<nint, byte*, nuint, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LChandlerVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "chandler_folder_prepare");
        LChandlerStartEntry = (delegate* unmanaged<void*, LChandlerMode, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, LChandlerVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "chandler_install_start");
    }

    public static LChandlerEntrance LChandlerEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public static LChandlerNotice LChandlerNoticeRead(byte[] lChandlerPayload) =>
        LChandlerReader.LChandlerNoticeRead(lChandlerPayload);

    public LChandlerStatusReply LChandlerStatusRead(LChandlerMode lChandlerMode)
    {
        LConductBox<(bool, LChandlerStatus)> lChandlerSlot = new()
        {
            lConductValue = (false, new LChandlerStatus(false, false, 0, false, string.Empty))
        };
        using GCHandle<LConductBox<(bool, LChandlerStatus)>> lChandlerPin = new(lChandlerSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LChandlerStatusEntry(
                lConductSession,
                lChandlerMode,
                GCHandle<LConductBox<(bool, LChandlerStatus)>>.ToIntPtr(lChandlerPin),
                &LChandlerReader.LChandlerStatusAccept));
        return new LChandlerStatusReply(lChandlerSlot.lConductValue.Item1, lChandlerSlot.lConductValue.Item2);
    }

    public LChandlerFolderReply LChandlerFolderPrepare(LChandlerMode lChandlerMode)
    {
        LProseSlot lChandlerFolderSlot = new();
        LProseSlot lProseSlot = new();
        LChandlerVerdict lChandlerVerdict = default;
        using GCHandle<LProseSlot> lChandlerFolderPin = new(lChandlerFolderSlot);
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lChandlerVerdict = LChandlerFolderEntry(
                lConductSession,
                lChandlerMode,
                GCHandle<LProseSlot>.ToIntPtr(lChandlerFolderPin),
                &LProseEntrance.LProseAccept,
                GCHandle<LProseSlot>.ToIntPtr(lProsePin),
                &LProseEntrance.LProseAccept));
        return new LChandlerFolderReply(
            lChandlerVerdict, lProseSlot.LProseValue, lChandlerFolderSlot.LProseValue);
    }

    public LChandlerReply LChandlerInstallStart(LChandlerMode lChandlerMode)
    {
        LProseSlot lProseSlot = new();
        LChandlerVerdict lChandlerVerdict = default;
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lChandlerVerdict = LChandlerStartEntry(
                lConductSession,
                lChandlerMode,
                GCHandle<LProseSlot>.ToIntPtr(lProsePin),
                &LProseEntrance.LProseAccept));
        return new LChandlerReply(lChandlerVerdict, lProseSlot.LProseValue);
    }

    internal static string LChandlerStringRead(LProseItem lChandlerItem) =>
        LProseEntrance.LProseRead(lChandlerItem);
}
