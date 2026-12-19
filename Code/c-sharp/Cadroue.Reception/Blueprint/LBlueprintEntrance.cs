#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LBlueprintEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, ulong, byte, byte, uint, uint, byte, char*, nuint, byte,
        LBlueprintVerdict> LBlueprintCommitEntry;
    private readonly delegate* unmanaged<void*, byte*, byte*, LBlueprintVerdict> LBlueprintOpenEntry;
    private readonly delegate* unmanaged<void*, byte*, nint,
        delegate* unmanaged<nint, LBlueprintReadingSnapshot*, void>, LBlueprintVerdict> LBlueprintReadEntry;
    private readonly delegate* unmanaged<void*, byte*, byte, nint,
        delegate* unmanaged<nint, LBlueprintTrialSnapshot*, void>, LBlueprintVerdict> LBlueprintTrialEntry;

    private LBlueprintEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LBlueprintCommitEntry = (delegate* unmanaged<void*, byte*, ulong, byte, byte, uint, uint, byte, char*,
            nuint,
            byte, LBlueprintVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "blueprint_draft_commit");
        LBlueprintOpenEntry = (delegate* unmanaged<void*, byte*, byte*, LBlueprintVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "blueprint_draft_open");
        LBlueprintReadEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LBlueprintReadingSnapshot*, void>, LBlueprintVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "blueprint_draft_read");
        LBlueprintTrialEntry = (delegate* unmanaged<void*, byte*, byte, nint, delegate* unmanaged<nint,
            LBlueprintTrialSnapshot*, void>, LBlueprintVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "blueprint_trial_read");
    }

    public static LBlueprintEntrance LBlueprintEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private const byte LBlueprintUpdateOrder = 0;
    private const byte LBlueprintTrialOrder = 2;
    private const byte LBlueprintApplyOrder = 3;
    private const byte LBlueprintCloseOrder = 4;
    private const byte LBlueprintCancelOrder = 5;

    private delegate LBlueprintVerdict LBlueprintInputAction(
        void* lConductSession, byte* lIdentityBytes, char* lBlueprintBuffer, nuint lBlueprintLength);

    private sealed class LBlueprintReadingSlot
    {
        public string[] LBlueprintContainerList { get; set; } = [];
        public string[] LBlueprintVideoList { get; set; } = [];
        public string[] LBlueprintAudioList { get; set; } = [];
        public string[] LBlueprintExtensionList { get; set; } = [];
        public bool LBlueprintFormatIssue { get; set; }
        public bool LBlueprintPresence { get; set; }
        public ulong LBlueprintRevision { get; set; }
        public string LBlueprintContainer { get; set; } = string.Empty;
        public string LBlueprintExtension { get; set; } = string.Empty;
        public string LBlueprintPattern { get; set; } = string.Empty;
        public string LBlueprintCollision { get; set; } = string.Empty;
        public string LBlueprintSuffix { get; set; } = string.Empty;
        public string LBlueprintLocation { get; set; } = string.Empty;
        public string LBlueprintFolder { get; set; } = string.Empty;
        public LBlueprintVideo LBlueprintVideo { get; set; } = new(
            default, string.Empty, string.Empty, string.Empty, string.Empty,
            false, false, 0, false, 0, string.Empty, string.Empty);
        public LBlueprintAudio LBlueprintAudio { get; set; } = new(
            false, default, string.Empty, string.Empty, string.Empty, string.Empty,
            false, 0, string.Empty);
    }

    private sealed class LBlueprintTrialSlot
    {
        public bool LBlueprintPresence { get; set; }
        public bool LBlueprintRunning { get; set; }
        public bool LBlueprintFailure { get; set; }
        public bool LBlueprintCancellation { get; set; }
        public bool LBlueprintRevisionPresence { get; set; }
        public ulong LBlueprintRevision { get; set; }
        public LBlueprintTrialRow[] LBlueprintRows { get; set; } = [];
    }

    public LBlueprintVerdict LBlueprintDraftOpen(Guid lBlueprintTab, out Guid lBlueprintKey)
    {
        var lBlueprintReply = lConductEntrance.LConductTabRun(lBlueprintTab, (lConductSession, lBlueprintTabBytes) =>
        {
            LIdentityBlock lIdentityBuffer = default;
            LBlueprintVerdict lBlueprintVerdict = LBlueprintOpenEntry(
                lConductSession, lBlueprintTabBytes, (byte*)&lIdentityBuffer);
            return (lBlueprintVerdict, lBlueprintKey: LIdentityEntrance.LIdentityRead(lIdentityBuffer));
        });
        lBlueprintKey = lBlueprintReply.lBlueprintKey;
        return lBlueprintReply.lBlueprintVerdict;
    }

    public LBlueprintReading LBlueprintDraftRead(Guid lBlueprintKey)
    {
        LBlueprintReadingSlot lBlueprintSlot = new();
        using GCHandle<LBlueprintReadingSlot> lBlueprintPin = new(lBlueprintSlot);
        LBlueprintVerdict lBlueprintVerdict = lConductEntrance.LConductTabRun(
            lBlueprintKey, (lConductSession, lIdentityBytes) =>
                LBlueprintReadEntry(
                    lConductSession,
                    lIdentityBytes,
                    GCHandle<LBlueprintReadingSlot>.ToIntPtr(lBlueprintPin),
                    &LBlueprintReadingAccept));
        return new LBlueprintReading(
            lBlueprintSlot.LBlueprintContainerList,
            lBlueprintSlot.LBlueprintExtensionList,
            lBlueprintSlot.LBlueprintVideoList,
            lBlueprintSlot.LBlueprintAudioList,
            lBlueprintSlot.LBlueprintFormatIssue,
            lBlueprintVerdict,
            lBlueprintSlot.LBlueprintPresence,
            lBlueprintSlot.LBlueprintRevision,
            lBlueprintSlot.LBlueprintContainer,
            lBlueprintSlot.LBlueprintExtension,
            lBlueprintSlot.LBlueprintPattern,
            lBlueprintSlot.LBlueprintCollision,
            lBlueprintSlot.LBlueprintSuffix,
            lBlueprintSlot.LBlueprintLocation,
            lBlueprintSlot.LBlueprintFolder,
            lBlueprintSlot.LBlueprintVideo,
            lBlueprintSlot.LBlueprintAudio);
    }

    public LBlueprintTrialReading LBlueprintTrialRead(Guid lBlueprintKey, byte lBlueprintStream)
    {
        LBlueprintTrialSlot lBlueprintSlot = new();
        using GCHandle<LBlueprintTrialSlot> lBlueprintPin = new(lBlueprintSlot);
        LBlueprintVerdict lBlueprintVerdict = lConductEntrance.LConductTabRun(
            lBlueprintKey, (lConductSession, lIdentityBytes) =>
                LBlueprintTrialEntry(
                    lConductSession,
                    lIdentityBytes,
                    lBlueprintStream,
                    GCHandle<LBlueprintTrialSlot>.ToIntPtr(lBlueprintPin),
                    &LBlueprintTrialAccept));
        return new LBlueprintTrialReading(
            lBlueprintVerdict,
            lBlueprintSlot.LBlueprintPresence,
            lBlueprintSlot.LBlueprintRunning,
            lBlueprintSlot.LBlueprintFailure,
            lBlueprintSlot.LBlueprintCancellation,
            lBlueprintSlot.LBlueprintRevisionPresence,
            lBlueprintSlot.LBlueprintRevision,
            lBlueprintSlot.LBlueprintRows);
    }

    public LBlueprintVerdict LBlueprintDraftApply(Guid lBlueprintKey, ulong lBlueprintRevision) =>
        lConductEntrance.LConductTabRun(lBlueprintKey, (lConductSession, lIdentityBytes) =>
            LBlueprintCommitEntry(
                lConductSession, lIdentityBytes, lBlueprintRevision, LBlueprintApplyOrder,
                0, 0, 0, 0, null, 0, 0));

    public LBlueprintVerdict LBlueprintDraftClose(Guid lBlueprintKey) =>
        lConductEntrance.LConductTabRun(lBlueprintKey, (lConductSession, lIdentityBytes) =>
            LBlueprintCommitEntry(
                lConductSession, lIdentityBytes, 0, LBlueprintCloseOrder, 0, 0, 0, 0, null, 0, 0));

    public LBlueprintVerdict LBlueprintDraftUpdate(
        Guid lBlueprintKey, ulong lBlueprintRevision, byte lBlueprintField,
        bool lBlueprintPresence, string lBlueprintValue, bool lBlueprintFlag) =>
        LBlueprintInputRun(lBlueprintKey, lBlueprintValue,
            (lConductSession, lIdentityBytes, lBlueprintBuffer, lBlueprintLength) =>
                LBlueprintCommitEntry(
                    lConductSession, lIdentityBytes, lBlueprintRevision, LBlueprintUpdateOrder,
                    lBlueprintField, 0, 0, Unsafe.BitCast<bool, byte>(lBlueprintPresence),
                    lBlueprintBuffer, lBlueprintLength, Unsafe.BitCast<bool, byte>(lBlueprintFlag)));

    public LBlueprintVerdict LBlueprintTrialStart(
        Guid lBlueprintKey, byte lBlueprintStream, bool lBlueprintPresence, string lBlueprintFolder) =>
        LBlueprintInputRun(lBlueprintKey, lBlueprintFolder,
            (lConductSession, lIdentityBytes, lBlueprintBuffer, lBlueprintLength) =>
                LBlueprintCommitEntry(
                    lConductSession, lIdentityBytes, 0, LBlueprintTrialOrder, lBlueprintStream, 0, 0,
                    Unsafe.BitCast<bool, byte>(lBlueprintPresence), lBlueprintBuffer, lBlueprintLength, 0));

    public LBlueprintVerdict LBlueprintTrialCancel(Guid lBlueprintKey) =>
        lConductEntrance.LConductTabRun(lBlueprintKey, (lConductSession, lIdentityBytes) =>
            LBlueprintCommitEntry(
                lConductSession, lIdentityBytes, 0, LBlueprintCancelOrder, 0, 0, 0, 0, null, 0, 0));

    private LBlueprintVerdict LBlueprintInputRun(
        Guid lBlueprintKey, string lBlueprintValue, LBlueprintInputAction lBlueprintAction) =>
        lConductEntrance.LConductTabRun(lBlueprintKey, (lConductSession, lIdentityBytes) =>
        {
            fixed (char* lBlueprintBuffer = lBlueprintValue)
            {
                return lBlueprintAction(
                    lConductSession, lIdentityBytes, lBlueprintBuffer, nuint.CreateChecked(lBlueprintValue.Length));
            }
        });

    private static string[] LBlueprintOptionRead(LBlueprintOptionSnapshot* lBlueprintPointer,
        nuint lBlueprintCount)
    {
        ReadOnlySpan<LBlueprintOptionSnapshot> lBlueprintSpan =
            new(lBlueprintPointer, int.CreateChecked(lBlueprintCount));
        string[] lBlueprintMenu = new string[lBlueprintSpan.Length];
        var lBlueprintReader = lBlueprintSpan.GetEnumerator();
        foreach (ref string lBlueprintResult in lBlueprintMenu.AsSpan())
        {
            lBlueprintReader.MoveNext();
            ref readonly LBlueprintOptionSnapshot lBlueprintOption = ref lBlueprintReader.Current;
            lBlueprintResult = LProseEntrance.LProseRead(
                lBlueprintOption.lBlueprintOptionBytes, lBlueprintOption.lBlueprintOptionLength);
        }
        return lBlueprintMenu;
    }

    [UnmanagedCallersOnly]
    private static void LBlueprintReadingAccept(
        nint lBlueprintContext, LBlueprintReadingSnapshot* lBlueprintSnapshot)
    {
        ref readonly LBlueprintReadingSnapshot lBlueprintData = ref *lBlueprintSnapshot;
        ref readonly LBlueprintVideoSnapshot lBlueprintVideo = ref lBlueprintData.lBlueprintVideo;
        ref readonly LBlueprintAudioSnapshot lBlueprintAudio = ref lBlueprintData.lBlueprintAudio;
        LBlueprintReadingSlot lBlueprintSlot =
            GCHandle<LBlueprintReadingSlot>.FromIntPtr(lBlueprintContext).Target;
        lBlueprintSlot.LBlueprintPresence = true;
        lBlueprintSlot.LBlueprintRevision = lBlueprintData.lBlueprintRevision;
        lBlueprintSlot.LBlueprintContainer = LProseEntrance.LProseRead(
            lBlueprintData.lBlueprintContainerBytes, lBlueprintData.lBlueprintContainerLength);
        lBlueprintSlot.LBlueprintExtension = LProseEntrance.LProseRead(
            lBlueprintData.lBlueprintExtensionBytes, lBlueprintData.lBlueprintExtensionLength);
        lBlueprintSlot.LBlueprintPattern = LProseEntrance.LProseRead(
            lBlueprintData.lBlueprintPatternBytes, lBlueprintData.lBlueprintPatternLength);
        lBlueprintSlot.LBlueprintCollision = LProseEntrance.LProseRead(
            lBlueprintData.lBlueprintCollisionBytes, lBlueprintData.lBlueprintCollisionLength);
        lBlueprintSlot.LBlueprintSuffix = LProseEntrance.LProseRead(
            lBlueprintData.lBlueprintSuffixBytes, lBlueprintData.lBlueprintSuffixLength);
        lBlueprintSlot.LBlueprintLocation = LProseEntrance.LProseRead(
            lBlueprintData.lBlueprintLocationBytes, lBlueprintData.lBlueprintLocationLength);
        lBlueprintSlot.LBlueprintFolder = LProseEntrance.LProseRead(
            lBlueprintData.lBlueprintFolderBytes, lBlueprintData.lBlueprintFolderLength);
        lBlueprintSlot.LBlueprintContainerList = LBlueprintOptionRead(
            lBlueprintData.lBlueprintOptionPointer, lBlueprintData.lBlueprintContainerCount);
        lBlueprintSlot.LBlueprintExtensionList = LBlueprintOptionRead(
            lBlueprintData.lBlueprintOptionPointer + lBlueprintData.lBlueprintContainerCount,
            lBlueprintData.lBlueprintExtensionCount);
        nuint lBlueprintOffset = lBlueprintData.lBlueprintContainerCount + lBlueprintData.lBlueprintExtensionCount;
        lBlueprintSlot.LBlueprintVideoList = LBlueprintOptionRead(
            lBlueprintData.lBlueprintOptionPointer + lBlueprintOffset, lBlueprintData.lBlueprintVideoCount);
        lBlueprintSlot.LBlueprintAudioList = LBlueprintOptionRead(
            lBlueprintData.lBlueprintOptionPointer + lBlueprintOffset + lBlueprintData.lBlueprintVideoCount,
            lBlueprintData.lBlueprintAudioCount);
        lBlueprintSlot.LBlueprintFormatIssue = Unsafe.BitCast<byte, bool>(lBlueprintData.lBlueprintFormatIssue);
        lBlueprintSlot.LBlueprintVideo = new LBlueprintVideo(
            lBlueprintVideo.lBlueprintMode,
            LProseEntrance.LProseRead(lBlueprintVideo.lBlueprintEncoderBytes, lBlueprintVideo.lBlueprintEncoderLength),
            LProseEntrance.LProseRead(lBlueprintVideo.lBlueprintRateBytes, lBlueprintVideo.lBlueprintRateLength),
            LProseEntrance.LProseRead(lBlueprintVideo.lBlueprintQualityBytes, lBlueprintVideo.lBlueprintQualityLength),
            LProseEntrance.LProseRead(lBlueprintVideo.lBlueprintSpeedBytes, lBlueprintVideo.lBlueprintSpeedLength),
            lBlueprintVideo.lBlueprintReactivity != 0,
            lBlueprintVideo.lBlueprintWidthPresence != 0,
            lBlueprintVideo.lBlueprintWidth,
            lBlueprintVideo.lBlueprintHeightPresence != 0,
            lBlueprintVideo.lBlueprintHeight,
            LProseEntrance.LProseRead(
                lBlueprintVideo.lBlueprintFramerateBytes, lBlueprintVideo.lBlueprintFramerateLength),
            LProseEntrance.LProseRead(lBlueprintVideo.lBlueprintLayoutBytes, lBlueprintVideo.lBlueprintLayoutLength));
        lBlueprintSlot.LBlueprintAudio = new LBlueprintAudio(
            lBlueprintAudio.lBlueprintInclusion != 0,
            lBlueprintAudio.lBlueprintMode,
            LProseEntrance.LProseRead(lBlueprintAudio.lBlueprintEncoderBytes, lBlueprintAudio.lBlueprintEncoderLength),
            LProseEntrance.LProseRead(lBlueprintAudio.lBlueprintRateBytes, lBlueprintAudio.lBlueprintRateLength),
            LProseEntrance.LProseRead(lBlueprintAudio.lBlueprintQualityBytes, lBlueprintAudio.lBlueprintQualityLength),
            LProseEntrance.LProseRead(lBlueprintAudio.lBlueprintSpeedBytes, lBlueprintAudio.lBlueprintSpeedLength),
            lBlueprintAudio.lBlueprintSamplePresence != 0,
            lBlueprintAudio.lBlueprintSample,
            LProseEntrance.LProseRead(lBlueprintAudio.lBlueprintChannelBytes, lBlueprintAudio.lBlueprintChannelLength));
    }

    [UnmanagedCallersOnly]
    private static void LBlueprintTrialAccept(
        nint lBlueprintContext, LBlueprintTrialSnapshot* lBlueprintSnapshot)
    {
        ref readonly LBlueprintTrialSnapshot lBlueprintData = ref *lBlueprintSnapshot;
        ReadOnlySpan<LBlueprintRowSnapshot> lBlueprintRowSpan =
            new(lBlueprintData.lBlueprintRows, int.CreateChecked(lBlueprintData.lBlueprintRowsLength));
        LBlueprintTrialRow[] lBlueprintRows = new LBlueprintTrialRow[lBlueprintRowSpan.Length];
        var lBlueprintReader = lBlueprintRowSpan.GetEnumerator();
        foreach (ref LBlueprintTrialRow lBlueprintResult in lBlueprintRows.AsSpan())
        {
            lBlueprintReader.MoveNext();
            ref readonly LBlueprintRowSnapshot lBlueprintRow = ref lBlueprintReader.Current;
            lBlueprintResult = new LBlueprintTrialRow(
                LProseEntrance.LProseRead(lBlueprintRow.lBlueprintFamilyBytes, lBlueprintRow.lBlueprintFamilyLength),
                LProseEntrance.LProseRead(lBlueprintRow.lBlueprintEncoderBytes, lBlueprintRow.lBlueprintEncoderLength),
                lBlueprintRow.lBlueprintSuccess != 0,
                LProseEntrance.LProseRead(lBlueprintRow.lBlueprintDetailBytes, lBlueprintRow.lBlueprintDetailLength));
        }

        LBlueprintTrialSlot lBlueprintSlot =
            GCHandle<LBlueprintTrialSlot>.FromIntPtr(lBlueprintContext).Target;
        lBlueprintSlot.LBlueprintPresence = true;
        lBlueprintSlot.LBlueprintRunning = lBlueprintData.lBlueprintRunning != 0;
        lBlueprintSlot.LBlueprintFailure = lBlueprintData.lBlueprintFailure != 0;
        lBlueprintSlot.LBlueprintCancellation = lBlueprintData.lBlueprintCancellation != 0;
        lBlueprintSlot.LBlueprintRevisionPresence = lBlueprintData.lBlueprintRevisionPresence != 0;
        lBlueprintSlot.LBlueprintRevision = lBlueprintData.lBlueprintRevision;
        lBlueprintSlot.LBlueprintRows = lBlueprintRows;
    }
}
