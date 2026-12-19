#nullable enable

using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LTroupeEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>
        LTroupeCancelEntry;
    private readonly delegate* unmanaged<void*, LTroupeVerb, byte, nint,
        delegate* unmanaged<nint, LTroupeCleanupItem*, void>, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        LTroupeVerdict> LTroupeCleanupEntry;
    private readonly delegate* unmanaged<void*, byte> LTroupeCloseEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LTroupeCommitItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict> LTroupeCommitEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LTroupeSnapshotItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict> LTroupeDraftEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LTroupeLocationItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict> LTroupeLocationEntry;
    private readonly delegate* unmanaged<void*, nint,
        delegate* unmanaged<nint, LTroupeNoticeItem*, nuint, void>, void> LTroupeNoticeEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LTroupeSnapshotItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict> LTroupeSnapshotEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>
        LTroupeStartEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LTroupeCommitItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict> LTroupeToggleEntry;
    private readonly delegate* unmanaged<void*, LTroupeSnapshotInput*, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict> LTroupeUpdateEntry;

    private LTroupeEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LTroupeCancelEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_course_cancel");
        LTroupeCleanupEntry = (delegate* unmanaged<
            void*, LTroupeVerb, byte, nint, delegate* unmanaged<nint, LTroupeCleanupItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_cleanup_run");
        LTroupeCloseEntry = (delegate* unmanaged<void*, byte>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_course_close");
        LTroupeCommitEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LTroupeCommitItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_course_commit");
        LTroupeDraftEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LTroupeSnapshotItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_draft_read");
        LTroupeLocationEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LTroupeLocationItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_location_read");
        LTroupeNoticeEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LTroupeNoticeItem*, nuint, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_notice_remove");
        LTroupeSnapshotEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LTroupeSnapshotItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_snapshot_read");
        LTroupeStartEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_course_start");
        LTroupeToggleEntry = (delegate* unmanaged<
            void*, byte*, nint, delegate* unmanaged<nint, LTroupeCommitItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_developer_toggle");
        LTroupeUpdateEntry = (delegate* unmanaged<
            void*, LTroupeSnapshotInput*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "troupe_draft_set");
    }

    public static LTroupeEntrance LTroupeEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private delegate LTroupeVerdict LTroupeInputAction(
        void* lConductSession, LTroupeSnapshotInput* lTroupeInput);

    public LTroupeReply LTroupeCourseStart() => LTroupeReplyRun(LTroupeStartEntry);

    public LTroupeSnapshotReply LTroupeSnapshotRead() => LTroupeSnapshotRun(LTroupeSnapshotEntry);

    public LTroupeSnapshotReply LTroupeDraftRead() => LTroupeSnapshotRun(LTroupeDraftEntry);

    public LTroupeReply LTroupeDraftSet(LTroupeSnapshot lTroupeSnapshot)
    {
        LProseSlot lProseSlot = new();
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        LTroupeVerdict lTroupeVerdict = LTroupeInputRun(
            lTroupeSnapshot,
            (lConductSession, lTroupeInput) => LTroupeUpdateEntry(
                lConductSession, lTroupeInput,
                GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept));
        return new LTroupeReply(lTroupeVerdict, lProseSlot.LProseValue);
    }

    private delegate LTroupeVerdict LTroupeCommitAction(void* lConductSession, nint lTroupeContext, nint lTroupeDetail);

    public LTroupeCommitReply LTroupeCourseCommit() =>
        LTroupeCommitRun((lConductSession, lTroupeContext, lTroupeDetail) =>
            LTroupeCommitEntry(lConductSession, lTroupeContext, &LTroupeReader.LTroupeCommitAccept,
                lTroupeDetail, &LProseEntrance.LProseAccept));

    private LTroupeCommitReply LTroupeCommitRun(LTroupeCommitAction lTroupeAction)
    {
        LConductBox<(bool, LTroupeCommitReading)> lTroupeSlot = new();
        LProseSlot lProseSlot = new();
        LTroupeVerdict lTroupeVerdict = default;
        using GCHandle<LConductBox<(bool, LTroupeCommitReading)>> lTroupePin = new(lTroupeSlot);
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lTroupeVerdict = lTroupeAction(lConductSession,
                GCHandle<LConductBox<(bool, LTroupeCommitReading)>>.ToIntPtr(lTroupePin),
                GCHandle<LProseSlot>.ToIntPtr(lProsePin)));
        return new LTroupeCommitReply(
            lTroupeVerdict, lProseSlot.LProseValue,
            lTroupeSlot.lConductValue.Item1, lTroupeSlot.lConductValue.Item2);
    }

    public LTroupeReply LTroupeCourseCancel() => LTroupeReplyRun(LTroupeCancelEntry);

    public bool LTroupeCourseClose()
    {
        byte lTroupeResult = default;
        lConductEntrance.LConductEntranceRun(
            lConductSession => lTroupeResult = LTroupeCloseEntry(lConductSession));
        return Unsafe.BitCast<byte, bool>(lTroupeResult);
    }

    public LTroupeLocationReply LTroupeLocationRead()
    {
        LConductBox<(bool, LTroupeLocation)> lTroupeSlot = new();
        LProseSlot lProseSlot = new();
        LTroupeVerdict lTroupeVerdict = default;
        using GCHandle<LConductBox<(bool, LTroupeLocation)>> lTroupePin = new(lTroupeSlot);
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lTroupeVerdict = LTroupeLocationEntry(
                lConductSession,
                GCHandle<LConductBox<(bool, LTroupeLocation)>>.ToIntPtr(lTroupePin),
                &LTroupeReader.LTroupeLocationAccept,
                GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept));
        return new LTroupeLocationReply(
            lTroupeVerdict, lProseSlot.LProseValue,
            lTroupeSlot.lConductValue.Item1, lTroupeSlot.lConductValue.Item2);
    }

    public LTroupeCleanupReply LTroupeCleanupRun(LTroupeVerb lTroupeVerb, bool lTroupeConfirmation)
    {
        LConductBox<(bool, LTroupeCleanup)> lTroupeSlot = new();
        LProseSlot lProseSlot = new();
        LTroupeVerdict lTroupeVerdict = default;
        using GCHandle<LConductBox<(bool, LTroupeCleanup)>> lTroupePin = new(lTroupeSlot);
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lTroupeVerdict = LTroupeCleanupEntry(
                lConductSession, lTroupeVerb, Unsafe.BitCast<bool, byte>(lTroupeConfirmation),
                GCHandle<LConductBox<(bool, LTroupeCleanup)>>.ToIntPtr(lTroupePin),
                &LTroupeReader.LTroupeCleanupAccept,
                GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept));
        return new LTroupeCleanupReply(
            lTroupeVerdict, lProseSlot.LProseValue,
            lTroupeSlot.lConductValue.Item1, lTroupeSlot.lConductValue.Item2);
    }

    public LTroupeNotice[] LTroupeNoticeRemove()
    {
        LConductBox<LTroupeNotice[]> lTroupeNoticeSlot = new() { lConductValue = [] };
        using GCHandle<LConductBox<LTroupeNotice[]>> lTroupeNoticePin = new(lTroupeNoticeSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LTroupeNoticeEntry(
                lConductSession,
                GCHandle<LConductBox<LTroupeNotice[]>>.ToIntPtr(lTroupeNoticePin),
                &LTroupeReader.LTroupeNoticeAccept));
        return lTroupeNoticeSlot.lConductValue!;
    }

    public LTroupeToggleReply LTroupeDeveloperToggle()
    {
        byte lTroupeStatus = default;
        LTroupeCommitReply lTroupeReply = LTroupeCommitRun((lConductSession, lTroupeContext, lTroupeDetail) =>
        {
            byte lTroupeOutput = default;
            LTroupeVerdict lTroupeVerdict = LTroupeToggleEntry(
                lConductSession, &lTroupeOutput, lTroupeContext, &LTroupeReader.LTroupeCommitAccept,
                lTroupeDetail, &LProseEntrance.LProseAccept);
            lTroupeStatus = lTroupeOutput;
            return lTroupeVerdict;
        });
        return new LTroupeToggleReply(
            lTroupeReply.LTroupeVerdict, lTroupeReply.LTroupeDetail, lTroupeStatus != 0,
            lTroupeReply.LTroupePresence, lTroupeReply.LTroupeCommitReading);
    }

    private LTroupeReply LTroupeReplyRun(
        delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>
            lTroupeFunction)
    {
        LProseSlot lProseSlot = new();
        LTroupeVerdict lTroupeVerdict = default;
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lTroupeVerdict = lTroupeFunction(
                lConductSession, GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept));
        return new LTroupeReply(lTroupeVerdict, lProseSlot.LProseValue);
    }

    private LTroupeSnapshotReply LTroupeSnapshotRun(
        delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LTroupeSnapshotItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LTroupeVerdict>
            lTroupeFunction)
    {
        LConductBox<(bool, LTroupeSnapshot)> lTroupeSlot = new();
        LProseSlot lProseSlot = new();
        LTroupeVerdict lTroupeVerdict = default;
        using GCHandle<LConductBox<(bool, LTroupeSnapshot)>> lTroupePin = new(lTroupeSlot);
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lTroupeVerdict = lTroupeFunction(
                lConductSession,
                GCHandle<LConductBox<(bool, LTroupeSnapshot)>>.ToIntPtr(lTroupePin),
                &LTroupeReader.LTroupeSnapshotAccept,
                GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept));
        return new LTroupeSnapshotReply(
            lTroupeVerdict, lProseSlot.LProseValue,
            lTroupeSlot.lConductValue.Item1, lTroupeSlot.lConductValue.Item2);
    }

    private LTroupeVerdict LTroupeInputRun(
        LTroupeSnapshot lTroupeSnapshot, LTroupeInputAction lTroupeAction)
    {
        LTroupeVerdict lTroupeVerdict = default;
        fixed (char* lTroupeFormatBuffer = lTroupeSnapshot.LTroupeFormatLevel)
        fixed (char* lTroupeFrameBuffer = lTroupeSnapshot.LTroupeFrameLevel)
        fixed (char* lTroupeWaveBuffer = lTroupeSnapshot.LTroupeWaveLevel)
        fixed (char* lTroupeMediaBuffer = lTroupeSnapshot.LTroupeMediaFolder)
        fixed (char* lTroupeLocationBuffer = lTroupeSnapshot.LTroupeLocationFolder)
        fixed (char* lTroupeLayoutBuffer = lTroupeSnapshot.LTroupeLayoutMode)
        fixed (char* lTroupeWheelBuffer = lTroupeSnapshot.LTroupeWheelMode)
        fixed (char* lTroupeLanguageBuffer = lTroupeSnapshot.LTroupeLanguage)
        fixed (char* lTroupeStartupBuffer = lTroupeSnapshot.LTroupeStartupMode)
        fixed (char* lTroupeTabsBuffer = lTroupeSnapshot.LTroupeStartupTabs)
        fixed (char* lTroupeVolumeBuffer = lTroupeSnapshot.LTroupeVolumeMode)
        fixed (char* lTroupePreviewBuffer = lTroupeSnapshot.LTroupePreviewEngine)
        fixed (char* lTroupeOrderBuffer = lTroupeSnapshot.LTroupeTimelineOrder)
        fixed (char* lTroupePaletteBuffer = lTroupeSnapshot.LTroupeSectionPalette)
        {
            LTroupeSnapshotInput lTroupeData = LTroupeReader.LTroupeInputBuild(
                in lTroupeSnapshot,
                lTroupeFormatBuffer,
                lTroupeFrameBuffer,
                lTroupeWaveBuffer,
                lTroupeMediaBuffer,
                lTroupeLocationBuffer,
                lTroupeLayoutBuffer,
                lTroupeWheelBuffer,
                lTroupeLanguageBuffer,
                lTroupeStartupBuffer,
                lTroupeTabsBuffer,
                lTroupeVolumeBuffer,
                lTroupePreviewBuffer,
                lTroupeOrderBuffer,
                lTroupePaletteBuffer);
            lConductEntrance.LConductEntranceRun(lConductSession =>
            {
                LTroupeSnapshotInput lTroupeInput = lTroupeData;
                lTroupeVerdict = lTroupeAction(lConductSession, &lTroupeInput);
            });
        }
        return lTroupeVerdict;
    }

    internal static string LTroupeStringRead(LProseItem lTroupeItem) =>
        LProseEntrance.LProseRead(lTroupeItem);

    internal static LTroupeNotice[] LTroupeArrayRead(
        LTroupeNoticeItem* lTroupeNoticePointer,
        nuint lTroupeNoticeCount,
        delegate*<LTroupeNoticeItem, LTroupeNotice> lTroupeReader) =>
        LProseEntrance.LProseArrayRead(lTroupeNoticePointer, lTroupeNoticeCount, lTroupeReader);
}
