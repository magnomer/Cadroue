namespace Cadroue.Capsule;

public enum LTurntableSlot
{
    LTurntableSlotStage,
    LTurntableSlotLens,
}

public enum LTurntableEngine
{
    LTurntableSystemMode,
    LTurntableFlyleafMode,
}

public enum LTurntableVerdict
{
    LTurntableAttachment,
    LTurntableDetachment,
    LTurntableStasis,
    LTurntableRefusal,
    LTurntableClosure,
    LTurntableAcceptance,
    LTurntableUnavailability,
    LTurntableDeferral,
}

public enum LTurntableSpark
{
    LTurntableSparkReadiness,
    LTurntableSparkAbsence,
    LTurntableSparkUnavailability,
    LTurntableSparkFailure,
    LTurntableSparkClosure,
}

public enum LTurntableTrace
{
    LTurntableTraceBrevity,
    LTurntableTraceVerbosity,
}

public enum LTurntableMotion
{
    LTurntableMotionPlayback,
    LTurntableMotionSuspension,
}

public enum LTurntablePosition
{
    LTurntablePositionPrecision,
    LTurntablePositionDrag,
}

public enum LTurntableResult
{
    LTurntableResultSuccess,
    LTurntableResultFailure,
    LTurntableResultCancellation,
}

public enum LTurntableShade
{
    LTurntableShadePlainness,
    LTurntableShadeColour,
}

public enum LTurntableUse
{
    LTurntableUseInactivity,
    LTurntableUseActivity,
}

public enum LTurntableBypass
{
    LTurntableBypassSource,
    LTurntableBypassFiltration,
}

public sealed record LTurntableDriver(Func<string, string, string, string, bool> LTurntableDriverAction);

public abstract record LTurntableSource;

public sealed record LTurntableFile(string LTurntableFilePath, string LTurntableFileFolder) : LTurntableSource
{
    public LTurntableFile(string lTurntableFilePath) : this(lTurntableFilePath, AppContext.BaseDirectory) { }
}

public sealed record LTurntableClip(string LTurntableClipPath, LTurntableShade LTurntableClipShade) : LTurntableSource;

public abstract record LTurntableSetting;

public sealed record LTurntableLevel(double LTurntableLevelVolume) : LTurntableSetting;

public abstract record LTurntablePicture : LTurntableSetting;

public sealed record LTurntableEffect(string LTurntableEffectChain) : LTurntablePicture;

public sealed record LTurntablePreview(
    int LTurntablePreviewBrightness,
    int LTurntablePreviewContrast,
    int LTurntablePreviewSaturation,
    int LTurntablePreviewHue,
    int LTurntablePreviewRotation,
    bool LTurntablePreviewMirror,
    bool LTurntablePreviewInversion) : LTurntablePicture;

public sealed record LTurntableSound(string LTurntableSoundChain) : LTurntableSetting;

public sealed record LTurntableTint(
    int LTurntableTintBrightness,
    int LTurntableTintContrast,
    int LTurntableTintSaturation,
    int LTurntableTintHue,
    int LTurntableTintRotation);

public sealed record LTurntableOptic(
    bool LTurntableOpticMirror,
    bool LTurntableOpticInversion,
    LTurntableUse LTurntableOpticUse,
    string LTurntableOpticAudio,
    LTurntableTint LTurntableOpticTint,
    string LTurntableOpticColor = "") : LTurntableSetting;

public sealed record LTurntableCradle(
    LTurntableVerdict LTurntableCradleAnswer,
    object? LTurntableCradleHost);

public sealed record LTurntableReading(TimeSpan LTurntableReadingPosition, bool LTurntableReadingCompletion);

public sealed record LTurntableAlteration(
    LTurntableSlot LTurntableAlterationSlot,
    LTurntableResult LTurntableAlterationResult,
    int? LTurntableAlterationToken,
    string LTurntableAlterationMessage);

public sealed record LTurntableNotice(
    string LTurntableNoticeMessage,
    bool LTurntableNoticeFault);

public sealed record LTurntableState(
    LTurntableEngine LTurntableStateDriver,
    string LTurntableStateSource,
    int? LTurntableStateToken,
    bool LTurntableStateReadiness,
    bool LTurntableStateCapability,
    bool LTurntableStateAudio,
    LTurntableBypass LTurntableStateBypass);

internal sealed record LTurntableScreen(nint LTurntableScreenSurface, nint LTurntableScreenOverlay);
