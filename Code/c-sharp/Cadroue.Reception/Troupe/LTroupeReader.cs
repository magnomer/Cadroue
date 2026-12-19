#nullable enable

using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

internal static class LTroupeReader
{
    [UnmanagedCallersOnly]
    internal static unsafe void LTroupeSnapshotAccept(nint lTroupeContext, LTroupeSnapshotItem* lTroupeItem) =>
        GCHandle<LConductBox<(bool, LTroupeSnapshot)>>.FromIntPtr(lTroupeContext).Target.lConductValue =
            (true, LTroupeSnapshotRead(in *lTroupeItem));

    [UnmanagedCallersOnly]
    internal static unsafe void LTroupeCommitAccept(nint lTroupeContext, LTroupeCommitItem* lTroupeItem) =>
        GCHandle<LConductBox<(bool, LTroupeCommitReading)>>.FromIntPtr(lTroupeContext).Target.lConductValue =
            (true, LTroupeCommitRead(in *lTroupeItem));

    [UnmanagedCallersOnly]
    internal static unsafe void LTroupeLocationAccept(nint lTroupeContext, LTroupeLocationItem* lTroupeItem) =>
        GCHandle<LConductBox<(bool, LTroupeLocation)>>.FromIntPtr(lTroupeContext).Target.lConductValue =
            (true, LTroupeLocationRead(in *lTroupeItem));

    [UnmanagedCallersOnly]
    internal static unsafe void LTroupeCleanupAccept(nint lTroupeContext, LTroupeCleanupItem* lTroupeItem) =>
        GCHandle<LConductBox<(bool, LTroupeCleanup)>>.FromIntPtr(lTroupeContext).Target.lConductValue =
            (true, LTroupeCleanupRead(in *lTroupeItem));

    [UnmanagedCallersOnly]
    internal static unsafe void LTroupeNoticeAccept(
        nint lTroupeContext, LTroupeNoticeItem* lTroupeNoticePointer, nuint lTroupeNoticeCount) =>
        GCHandle<LConductBox<LTroupeNotice[]>>.FromIntPtr(lTroupeContext).Target.lConductValue =
            LTroupeEntrance.LTroupeArrayRead(lTroupeNoticePointer, lTroupeNoticeCount, &LTroupeNoticeRead);

    internal static unsafe LTroupeSnapshotInput LTroupeInputBuild(
        in LTroupeSnapshot lTroupeSnapshot,
        char* lTroupeFormatBuffer,
        char* lTroupeFrameBuffer,
        char* lTroupeWaveBuffer,
        char* lTroupeMediaBuffer,
        char* lTroupeLocationBuffer,
        char* lTroupeLayoutBuffer,
        char* lTroupeWheelBuffer,
        char* lTroupeLanguageBuffer,
        char* lTroupeStartupBuffer,
        char* lTroupeTabsBuffer,
        char* lTroupeVolumeBuffer,
        char* lTroupePreviewBuffer,
        char* lTroupeOrderBuffer,
        char* lTroupePaletteBuffer) => new()
        {
            lTroupeConfirmation = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeConfirmation),
            lTroupeRelayEmptying = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeRelayEmptying),
            lTroupeVerbosity = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeVerbosity),
            lTroupeStorageMode = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeStorageMode),
            lTroupeOverlapAllowance = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeOverlapAllowance),
            lTroupeFailureSuspension = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeFailureSuspension),
            lTroupeFormatLevel = LTroupeWideBuild(lTroupeFormatBuffer, lTroupeSnapshot.LTroupeFormatLevel),
            lTroupeFrameLevel = LTroupeWideBuild(lTroupeFrameBuffer, lTroupeSnapshot.LTroupeFrameLevel),
            lTroupeWaveLevel = LTroupeWideBuild(lTroupeWaveBuffer, lTroupeSnapshot.LTroupeWaveLevel),
            lTroupeAutoActivity = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeAutoActivity),
            lTroupeCleanupActivity = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeCleanupActivity),
            lTroupeCleanupDays = lTroupeSnapshot.LTroupeCleanupDays,
            lTroupeMediaFolder = LTroupeWideBuild(lTroupeMediaBuffer, lTroupeSnapshot.LTroupeMediaFolder),
            lTroupeListSharing = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeListSharing),
            lTroupeLocationFolder = LTroupeWideBuild(lTroupeLocationBuffer, lTroupeSnapshot.LTroupeLocationFolder),
            lTroupeLayoutMode = LTroupeWideBuild(lTroupeLayoutBuffer, lTroupeSnapshot.LTroupeLayoutMode),
            lTroupeWheelMode = LTroupeWideBuild(lTroupeWheelBuffer, lTroupeSnapshot.LTroupeWheelMode),
            lTroupeDragMode = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeDragMode),
            lTroupeDeveloperMode = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeDeveloperMode),
            lTroupeLanguage = LTroupeWideBuild(lTroupeLanguageBuffer, lTroupeSnapshot.LTroupeLanguage),
            lTroupeStartupMode = LTroupeWideBuild(lTroupeStartupBuffer, lTroupeSnapshot.LTroupeStartupMode),
            lTroupeStartupTabs = LTroupeWideBuild(lTroupeTabsBuffer, lTroupeSnapshot.LTroupeStartupTabs),
            lTroupeMediaStatus = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeMediaStatus),
            lTroupeAutoplay = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeAutoplay),
            lTroupeVolumeMode = LTroupeWideBuild(lTroupeVolumeBuffer, lTroupeSnapshot.LTroupeVolumeMode),
            lTroupeVolumeDefault = lTroupeSnapshot.LTroupeVolumeDefault,
            lTroupePreviewEngine = LTroupeWideBuild(lTroupePreviewBuffer, lTroupeSnapshot.LTroupePreviewEngine),
            lTroupeTimelineOrder = LTroupeWideBuild(lTroupeOrderBuffer, lTroupeSnapshot.LTroupeTimelineOrder),
            lTroupeFramePixels = lTroupeSnapshot.LTroupeFramePixels,
            lTroupeFrameDelay = lTroupeSnapshot.LTroupeFrameDelay,
            lTroupeWaveDefault = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeWaveDefault),
            lTroupeSectionPalette = LTroupeWideBuild(lTroupePaletteBuffer, lTroupeSnapshot.LTroupeSectionPalette),
            lTroupeRetryStatus = Unsafe.BitCast<bool, byte>(lTroupeSnapshot.LTroupeRetryStatus),
            lTroupeRetryMaximum = lTroupeSnapshot.LTroupeRetryMaximum,
        };

    private static unsafe LTroupeWideItem LTroupeWideBuild(char* lTroupeUnit, string lTroupeValue) => new()
    {
        lTroupeUnit = lTroupeUnit,
        lTroupeLength = nuint.CreateChecked(lTroupeValue.Length)
    };

    private static unsafe LTroupeSnapshot LTroupeSnapshotRead(ref readonly LTroupeSnapshotItem lTroupeData) =>
        new(
            lTroupeData.lTroupeConfirmation != 0,
            lTroupeData.lTroupeRelayEmptying != 0,
            lTroupeData.lTroupeVerbosity != 0,
            lTroupeData.lTroupeStorageMode != 0,
            lTroupeData.lTroupeOverlapAllowance != 0,
            lTroupeData.lTroupeFailureSuspension != 0,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeFormatLevel),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeFrameLevel),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeWaveLevel),
            lTroupeData.lTroupeAutoActivity != 0,
            lTroupeData.lTroupeCleanupActivity != 0,
            lTroupeData.lTroupeCleanupDays,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeMediaFolder),
            lTroupeData.lTroupeListSharing != 0,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeLocationFolder),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeLayoutMode),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeWheelMode),
            lTroupeData.lTroupeDragMode != 0,
            lTroupeData.lTroupeDeveloperMode != 0,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeLanguage),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeStartupMode),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeStartupTabs),
            lTroupeData.lTroupeMediaStatus != 0,
            lTroupeData.lTroupeAutoplay != 0,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeVolumeMode),
            lTroupeData.lTroupeVolumeDefault,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupePreviewEngine),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeTimelineOrder),
            lTroupeData.lTroupeFramePixels,
            lTroupeData.lTroupeFrameDelay,
            lTroupeData.lTroupeWaveDefault != 0,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeSectionPalette),
            lTroupeData.lTroupeRetryStatus != 0,
            lTroupeData.lTroupeRetryMaximum);

    private static unsafe LTroupeCommitReading LTroupeCommitRead(ref readonly LTroupeCommitItem lTroupeData) =>
        new(
            lTroupeData.lTroupeApplyKind,
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeApplyDetail));

    private static unsafe LTroupeLocation LTroupeLocationRead(ref readonly LTroupeLocationItem lTroupeData) =>
        new(
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeDefaultRoot),
            LTroupeEntrance.LTroupeStringRead(lTroupeData.lTroupeEffectiveRoot),
            lTroupeData.lTroupeApplyStatus != 0,
            lTroupeData.lTroupeRunningStatus != 0);

    private static unsafe LTroupeCleanup LTroupeCleanupRead(ref readonly LTroupeCleanupItem lTroupeData) =>
        new(
            lTroupeData.lTroupeResultVerb,
            lTroupeData.lTroupeRemovedCount);

    private static unsafe LTroupeNotice LTroupeNoticeRead(LTroupeNoticeItem lTroupeItem) =>
        new(
            lTroupeItem.lTroupeNoticeKind,
            LTroupeEntrance.LTroupeStringRead(lTroupeItem.lTroupeNoticeDetail));
}
