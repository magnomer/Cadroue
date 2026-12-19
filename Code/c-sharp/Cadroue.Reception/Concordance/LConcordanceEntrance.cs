#nullable enable

using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LConcordanceEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        LConcordanceVerdict> LConcordanceStartEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>, void>
        LConcordanceSnapshotEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict> LConcordanceDraftEntry;
    private readonly delegate* unmanaged<void*, LConcordanceCommand, char*, nuint,
        nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict> LConcordanceSetEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict> LConcordanceDefaultEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict> LConcordanceCommitEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        LConcordanceVerdict> LConcordanceCancelEntry;
    private readonly delegate* unmanaged<void*, byte> LConcordanceCloseEntry;

    private LConcordanceEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LConcordanceStartEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_course_start");
        LConcordanceSnapshotEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_snapshot_read");
        LConcordanceDraftEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_draft_read");
        LConcordanceSetEntry = (delegate* unmanaged<
            void*, LConcordanceCommand, char*, nuint,
            nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_binding_set");
        LConcordanceDefaultEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_default_apply");
        LConcordanceCommitEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_course_commit");
        LConcordanceCancelEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_course_cancel");
        LConcordanceCloseEntry = (delegate* unmanaged<void*, byte>)
            NativeLibrary.GetExport(lConductLibrary, "concordance_course_close");
    }

    private sealed class LConcordanceSlot
    {
        public bool LConcordancePresence { get; set; }
        public LConcordanceBinding[] LConcordanceList { get; set; } = [];
    }

    public static LConcordanceEntrance LConcordanceEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public LConcordanceReply LConcordanceCourseStart() =>
        LConcordanceReplyRun(LConcordanceStartEntry);

    public LConcordanceBinding[] LConcordanceSnapshotRead()
    {
        LConcordanceSlot lConcordanceSlot = new();
        using GCHandle<LConcordanceSlot> lConcordancePin = new(lConcordanceSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LConcordanceSnapshotEntry(
                lConductSession, GCHandle<LConcordanceSlot>.ToIntPtr(lConcordancePin), &LConcordanceBatchAccept));
        return lConcordanceSlot.LConcordanceList;
    }

    public LConcordanceListReply LConcordanceDraftRead() =>
        LConcordanceListRun(LConcordanceDraftEntry);

    public LConcordanceListReply LConcordanceBindingSet(
        LConcordanceCommand lConcordanceCommand, string lConcordanceGesture) =>
        LConcordanceListRun((lConductSession, lConcordanceContext, lConcordanceDetail) =>
        {
            fixed (char* lConcordanceBuffer = lConcordanceGesture)
            {
                return LConcordanceSetEntry(
                    lConductSession, lConcordanceCommand, lConcordanceBuffer,
                    nuint.CreateChecked(lConcordanceGesture.Length),
                    lConcordanceContext, &LConcordanceBatchAccept,
                    lConcordanceDetail, &LProseEntrance.LProseAccept);
            }
        });

    public LConcordanceListReply LConcordanceDefaultApply() =>
        LConcordanceListRun(LConcordanceDefaultEntry);

    public LConcordanceListReply LConcordanceCourseCommit() =>
        LConcordanceListRun(LConcordanceCommitEntry);

    public LConcordanceReply LConcordanceCourseCancel() =>
        LConcordanceReplyRun(LConcordanceCancelEntry);

    public bool LConcordanceCourseClose()
    {
        byte lConcordanceResult = default;
        lConductEntrance.LConductEntranceRun(
            lConductSession => lConcordanceResult = LConcordanceCloseEntry(lConductSession));
        return Unsafe.BitCast<byte, bool>(lConcordanceResult);
    }

    private LConcordanceReply LConcordanceReplyRun(
        delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>
            lConcordanceFunction)
    {
        LProseSlot lProseSlot = new();
        LConcordanceVerdict lConcordanceVerdict = default;
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lConcordanceVerdict = lConcordanceFunction(
                lConductSession, GCHandle<LProseSlot>.ToIntPtr(lProsePin), &LProseEntrance.LProseAccept));
        return new LConcordanceReply(lConcordanceVerdict, lProseSlot.LProseValue);
    }

    private LConcordanceListReply LConcordanceListRun(
        delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LConcordanceBatchItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LConcordanceVerdict>
            lConcordanceFunction) =>
        LConcordanceListRun((lConductSession, lConcordanceContext, lConcordanceDetail) =>
            lConcordanceFunction(lConductSession, lConcordanceContext, &LConcordanceBatchAccept,
                lConcordanceDetail, &LProseEntrance.LProseAccept));

    private delegate LConcordanceVerdict LConcordanceListAction(
        void* lConductSession, nint lConcordanceContext, nint lConcordanceDetail);

    private LConcordanceListReply LConcordanceListRun(LConcordanceListAction lConcordanceAction)
    {
        LConcordanceSlot lConcordanceSlot = new();
        LProseSlot lProseSlot = new();
        LConcordanceVerdict lConcordanceVerdict = default;
        using GCHandle<LConcordanceSlot> lConcordancePin = new(lConcordanceSlot);
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lConcordanceVerdict = lConcordanceAction(lConductSession,
                GCHandle<LConcordanceSlot>.ToIntPtr(lConcordancePin), GCHandle<LProseSlot>.ToIntPtr(lProsePin)));
        return new LConcordanceListReply(
            lConcordanceVerdict,
            lProseSlot.LProseValue,
            lConcordanceSlot.LConcordancePresence,
            lConcordanceSlot.LConcordanceList);
    }

    [UnmanagedCallersOnly]
    private static void LConcordanceBatchAccept(
        nint lConcordanceContext, LConcordanceBatchItem* lConcordanceBatch)
    {
        LConcordanceSlot lConcordanceSlot = GCHandle<LConcordanceSlot>.FromIntPtr(lConcordanceContext).Target;
        lConcordanceSlot.LConcordanceList = LProseEntrance.LProseArrayRead<LConcordanceItem, LConcordanceBinding>(
            lConcordanceBatch->lConcordancePointer, lConcordanceBatch->lConcordanceCount, &LConcordanceEntryRead);
        lConcordanceSlot.LConcordancePresence = true;
    }

    private static LConcordanceBinding LConcordanceEntryRead(LConcordanceItem lConcordanceItem) =>
        new(
            lConcordanceItem.lConcordanceAction,
            lConcordanceItem.lConcordanceScope,
            LProseEntrance.LProseRead(lConcordanceItem.lConcordanceGesture));
}
