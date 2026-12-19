#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LTroupeWideItem
{
    public char* lTroupeUnit;
    public nuint lTroupeLength;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LTroupeSnapshotInput
{
    public byte lTroupeConfirmation;
    public byte lTroupeRelayEmptying;
    public byte lTroupeVerbosity;
    public byte lTroupeStorageMode;
    public byte lTroupeOverlapAllowance;
    public byte lTroupeFailureSuspension;
    public LTroupeWideItem lTroupeFormatLevel;
    public LTroupeWideItem lTroupeFrameLevel;
    public LTroupeWideItem lTroupeWaveLevel;
    public byte lTroupeAutoActivity;
    public byte lTroupeCleanupActivity;
    public uint lTroupeCleanupDays;
    public LTroupeWideItem lTroupeMediaFolder;
    public byte lTroupeListSharing;
    public LTroupeWideItem lTroupeLocationFolder;
    public LTroupeWideItem lTroupeLayoutMode;
    public LTroupeWideItem lTroupeWheelMode;
    public byte lTroupeDragMode;
    public byte lTroupeDeveloperMode;
    public LTroupeWideItem lTroupeLanguage;
    public LTroupeWideItem lTroupeStartupMode;
    public LTroupeWideItem lTroupeStartupTabs;
    public byte lTroupeMediaStatus;
    public byte lTroupeAutoplay;
    public LTroupeWideItem lTroupeVolumeMode;
    public uint lTroupeVolumeDefault;
    public LTroupeWideItem lTroupePreviewEngine;
    public LTroupeWideItem lTroupeTimelineOrder;
    public uint lTroupeFramePixels;
    public uint lTroupeFrameDelay;
    public byte lTroupeWaveDefault;
    public LTroupeWideItem lTroupeSectionPalette;
    public byte lTroupeRetryStatus;
    public uint lTroupeRetryMaximum;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LTroupeSnapshotItem
{
    public byte lTroupeConfirmation;
    public byte lTroupeRelayEmptying;
    public byte lTroupeVerbosity;
    public byte lTroupeStorageMode;
    public byte lTroupeOverlapAllowance;
    public byte lTroupeFailureSuspension;
    public LProseItem lTroupeFormatLevel;
    public LProseItem lTroupeFrameLevel;
    public LProseItem lTroupeWaveLevel;
    public byte lTroupeAutoActivity;
    public byte lTroupeCleanupActivity;
    public uint lTroupeCleanupDays;
    public LProseItem lTroupeMediaFolder;
    public byte lTroupeListSharing;
    public LProseItem lTroupeLocationFolder;
    public LProseItem lTroupeLayoutMode;
    public LProseItem lTroupeWheelMode;
    public byte lTroupeDragMode;
    public byte lTroupeDeveloperMode;
    public LProseItem lTroupeLanguage;
    public LProseItem lTroupeStartupMode;
    public LProseItem lTroupeStartupTabs;
    public byte lTroupeMediaStatus;
    public byte lTroupeAutoplay;
    public LProseItem lTroupeVolumeMode;
    public uint lTroupeVolumeDefault;
    public LProseItem lTroupePreviewEngine;
    public LProseItem lTroupeTimelineOrder;
    public uint lTroupeFramePixels;
    public uint lTroupeFrameDelay;
    public byte lTroupeWaveDefault;
    public LProseItem lTroupeSectionPalette;
    public byte lTroupeRetryStatus;
    public uint lTroupeRetryMaximum;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LTroupeCommitItem
{
    public LTroupeApplyKind lTroupeApplyKind;
    public LProseItem lTroupeApplyDetail;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LTroupeLocationItem
{
    public LProseItem lTroupeDefaultRoot;
    public LProseItem lTroupeEffectiveRoot;
    public byte lTroupeApplyStatus;
    public byte lTroupeRunningStatus;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LTroupeCleanupItem
{
    public LTroupeVerb lTroupeResultVerb;
    public nuint lTroupeRemovedCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LTroupeNoticeItem
{
    public LTroupeNoticeKind lTroupeNoticeKind;
    public LProseItem lTroupeNoticeDetail;
}
