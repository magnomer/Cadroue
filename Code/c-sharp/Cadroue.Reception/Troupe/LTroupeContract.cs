#nullable enable

namespace Cadroue.Reception;

public enum LTroupeVerdict : byte
{
    LTroupeAcceptance = 1,
    LTroupeStasis = 2,
    LTroupeDeclination = 3,
    LTroupeRefusalAbsence = 4,
    LTroupeRefusalIntegrity = 5,
    LTroupeRefusalActivation = 6,
    LTroupeRefusalValue = 7,
    LTroupeRefusalConflict = 8,
    LTroupeRefusalFailure = 13,
    LTroupeRefusalWork = 14,
    LTroupeRefusalOperation = 15,
    LTroupeRefusalStandstill = 16,
    LTroupeRefusalRepetition = 18,
    LTroupeRefusalActivity = 19,
    LTroupeRefusalVerb = 22
}

public enum LTroupeApplyKind : byte
{
    LTroupeApplyOmission = 0,
    LTroupeApplyCompletion = 1,
    LTroupeApplyOccupancy = 3,
    LTroupeApplyConflict = 4
}

public enum LTroupeVerb : byte
{
    LTroupeVerbClearance = 0,
    LTroupeVerbRestoration = 1,
    LTroupeVerbDeletion = 2
}

public enum LTroupeNoticeKind : byte
{
    LTroupeNoticeAdjustment = 1
}

public readonly record struct LTroupeNotice(
    LTroupeNoticeKind LTroupeNoticeKind,
    string LTroupeNoticeDetail);

public readonly record struct LTroupeSnapshot(
    bool LTroupeConfirmation,
    bool LTroupeRelayEmptying,
    bool LTroupeVerbosity,
    bool LTroupeStorageMode,
    bool LTroupeOverlapAllowance,
    bool LTroupeFailureSuspension,
    string LTroupeFormatLevel,
    string LTroupeFrameLevel,
    string LTroupeWaveLevel,
    bool LTroupeAutoActivity,
    bool LTroupeCleanupActivity,
    uint LTroupeCleanupDays,
    string LTroupeMediaFolder,
    bool LTroupeListSharing,
    string LTroupeLocationFolder,
    string LTroupeLayoutMode,
    string LTroupeWheelMode,
    bool LTroupeDragMode,
    bool LTroupeDeveloperMode,
    string LTroupeLanguage,
    string LTroupeStartupMode,
    string LTroupeStartupTabs,
    bool LTroupeMediaStatus,
    bool LTroupeAutoplay,
    string LTroupeVolumeMode,
    uint LTroupeVolumeDefault,
    string LTroupePreviewEngine,
    string LTroupeTimelineOrder,
    uint LTroupeFramePixels,
    uint LTroupeFrameDelay,
    bool LTroupeWaveDefault,
    string LTroupeSectionPalette,
    bool LTroupeRetryStatus,
    uint LTroupeRetryMaximum);

public readonly record struct LTroupeCommitReading(
    LTroupeApplyKind LTroupeApplyKind,
    string LTroupeApplyDetail);

public readonly record struct LTroupeLocation(
    string LTroupeDefaultRoot,
    string LTroupeEffectiveRoot,
    bool LTroupeApplyStatus,
    bool LTroupeRunningStatus);

public readonly record struct LTroupeCleanup(
    LTroupeVerb LTroupeResultVerb,
    nuint LTroupeRemovedCount);

public readonly record struct LTroupeReply(
    LTroupeVerdict LTroupeVerdict,
    string LTroupeDetail);

public readonly record struct LTroupeSnapshotReply(
    LTroupeVerdict LTroupeVerdict,
    string LTroupeDetail,
    bool LTroupePresence,
    LTroupeSnapshot LTroupeSnapshot);

public readonly record struct LTroupeCommitReply(
    LTroupeVerdict LTroupeVerdict,
    string LTroupeDetail,
    bool LTroupePresence,
    LTroupeCommitReading LTroupeCommitReading);

public readonly record struct LTroupeLocationReply(
    LTroupeVerdict LTroupeVerdict,
    string LTroupeDetail,
    bool LTroupePresence,
    LTroupeLocation LTroupeLocation);

public readonly record struct LTroupeCleanupReply(
    LTroupeVerdict LTroupeVerdict,
    string LTroupeDetail,
    bool LTroupePresence,
    LTroupeCleanup LTroupeCleanup);

public readonly record struct LTroupeToggleReply(
    LTroupeVerdict LTroupeVerdict,
    string LTroupeDetail,
    bool LTroupeDeveloperStatus,
    bool LTroupePresence,
    LTroupeCommitReading LTroupeCommitReading);
