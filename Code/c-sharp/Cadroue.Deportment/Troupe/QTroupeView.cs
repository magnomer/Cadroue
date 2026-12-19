using System.Collections.ObjectModel;
using System.Globalization;
using System.Linq;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QTroupeView
{
    internal static void QTroupeSnapshotApply(QTroupeEntrance qTroupeEntrance, LTroupeSnapshot lTroupeSnapshot)
    {
        qTroupeEntrance.QTroupeStartupMode = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeStartupList, lTroupeSnapshot.LTroupeStartupMode, "last_session");
        qTroupeEntrance.QTroupeMediaStatus = lTroupeSnapshot.LTroupeMediaStatus;
        qTroupeEntrance.QTroupeConfirmation = lTroupeSnapshot.LTroupeConfirmation;
        qTroupeEntrance.QTroupeRelayEmptying = lTroupeSnapshot.LTroupeRelayEmptying;
        qTroupeEntrance.QTroupeLayoutMode = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeLayoutList, lTroupeSnapshot.LTroupeLayoutMode, "vertical");
        qTroupeEntrance.QTroupeLanguage = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeLanguageList, lTroupeSnapshot.LTroupeLanguage, "en");

        qTroupeEntrance.QTroupeMediaFolder = lTroupeSnapshot.LTroupeMediaFolder;
        qTroupeEntrance.QTroupeLocationFolder = lTroupeSnapshot.LTroupeLocationFolder;
        qTroupeEntrance.QTroupeCleanupActivity = lTroupeSnapshot.LTroupeCleanupActivity;
        qTroupeEntrance.QTroupeCleanupDays = lTroupeSnapshot.LTroupeCleanupDays;
        qTroupeEntrance.QTroupeStorageKey = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeStorageList,
            lTroupeSnapshot.LTroupeStorageMode ? "workspace" : "file_location",
            "file_location");

        qTroupeEntrance.QTroupePreviewEngine = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeEngineList, lTroupeSnapshot.LTroupePreviewEngine, "flyleaf");
        qTroupeEntrance.QTroupeAutoplay = lTroupeSnapshot.LTroupeAutoplay;
        qTroupeEntrance.QTroupeVolumeMode = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeVolumeList, lTroupeSnapshot.LTroupeVolumeMode, "unified");
        qTroupeEntrance.QTroupeVolumeDefault = lTroupeSnapshot.LTroupeVolumeDefault;
        qTroupeEntrance.QTroupeWheelMode = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeWheelList, lTroupeSnapshot.LTroupeWheelMode, "seek");
        qTroupeEntrance.QTroupeDragMode = lTroupeSnapshot.LTroupeDragMode;

        qTroupeEntrance.QTroupeTimelineOrder = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupeOrderList, lTroupeSnapshot.LTroupeTimelineOrder, "map_first");
        qTroupeEntrance.QTroupeFramePixels = lTroupeSnapshot.LTroupeFramePixels;
        qTroupeEntrance.QTroupeFrameDelay = lTroupeSnapshot.LTroupeFrameDelay;
        qTroupeEntrance.QTroupeOverlapAllowance = lTroupeSnapshot.LTroupeOverlapAllowance;
        qTroupeEntrance.QTroupeWaveDefault = lTroupeSnapshot.LTroupeWaveDefault;
        qTroupeEntrance.QTroupeSectionPalette = QTroupePanel.QTroupePaletteResolve(
            qTroupeEntrance.QTroupePaletteList, lTroupeSnapshot.LTroupeSectionPalette, "Cadroue");

        qTroupeEntrance.QTroupeFailureSuspension = lTroupeSnapshot.LTroupeFailureSuspension;
        qTroupeEntrance.QTroupeRetryStatus = lTroupeSnapshot.LTroupeRetryStatus;
        qTroupeEntrance.QTroupeRetryMaximum = lTroupeSnapshot.LTroupeRetryMaximum;
        qTroupeEntrance.QTroupeFormatLevel = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupePriorityList, lTroupeSnapshot.LTroupeFormatLevel, "low");
        qTroupeEntrance.QTroupeFrameLevel = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupePriorityList, lTroupeSnapshot.LTroupeFrameLevel, "normal");
        qTroupeEntrance.QTroupeWaveLevel = QTroupePanel.QTroupeOptionResolve(
            qTroupeEntrance.QTroupePriorityList, lTroupeSnapshot.LTroupeWaveLevel, "low");
    }

    internal static LTroupeSnapshot QTroupeSnapshotBuild(
        QTroupeEntrance qTroupeEntrance, LTroupeSnapshot lTroupeCurrent) =>
        lTroupeCurrent with
        {
            LTroupeConfirmation = qTroupeEntrance.QTroupeConfirmation,
            LTroupeRelayEmptying = qTroupeEntrance.QTroupeRelayEmptying,
            LTroupeStorageMode = string.Equals(
                QTroupeValueRead(qTroupeEntrance.QTroupeStorageKey, "file_location"),
                "workspace",
                StringComparison.OrdinalIgnoreCase),
            LTroupeOverlapAllowance = qTroupeEntrance.QTroupeOverlapAllowance,
            LTroupeFailureSuspension = qTroupeEntrance.QTroupeFailureSuspension,
            LTroupeFormatLevel = QTroupeValueRead(qTroupeEntrance.QTroupeFormatLevel, "low"),
            LTroupeFrameLevel = QTroupeValueRead(qTroupeEntrance.QTroupeFrameLevel, "normal"),
            LTroupeWaveLevel = QTroupeValueRead(qTroupeEntrance.QTroupeWaveLevel, "low"),
            LTroupeCleanupActivity = qTroupeEntrance.QTroupeCleanupActivity,
            LTroupeCleanupDays = (uint)Math.Round(qTroupeEntrance.QTroupeCleanupDays),
            LTroupeMediaFolder = qTroupeEntrance.QTroupeMediaFolder.Trim(),
            LTroupeLocationFolder = qTroupeEntrance.QTroupeLocationFolder.Trim(),
            LTroupeLayoutMode = QTroupeValueRead(qTroupeEntrance.QTroupeLayoutMode, "vertical"),
            LTroupeWheelMode = QTroupeValueRead(qTroupeEntrance.QTroupeWheelMode, "seek"),
            LTroupeDragMode = qTroupeEntrance.QTroupeDragMode,
            LTroupeLanguage = QTroupeValueRead(qTroupeEntrance.QTroupeLanguage, "en"),
            LTroupeStartupMode = QTroupeValueRead(qTroupeEntrance.QTroupeStartupMode, "last_session"),
            LTroupeStartupTabs = QTroupeTabFormat(qTroupeEntrance.QTroupeTabList),
            LTroupeMediaStatus = qTroupeEntrance.QTroupeMediaStatus,
            LTroupeAutoplay = qTroupeEntrance.QTroupeAutoplay,
            LTroupeVolumeMode = QTroupeValueRead(qTroupeEntrance.QTroupeVolumeMode, "unified"),
            LTroupeVolumeDefault = (uint)Math.Round(qTroupeEntrance.QTroupeVolumeDefault),
            LTroupePreviewEngine = QTroupeValueRead(qTroupeEntrance.QTroupePreviewEngine, "flyleaf"),
            LTroupeTimelineOrder = QTroupeValueRead(qTroupeEntrance.QTroupeTimelineOrder, "map_first"),
            LTroupeFramePixels = (uint)Math.Round(qTroupeEntrance.QTroupeFramePixels),
            LTroupeFrameDelay = (uint)Math.Round(qTroupeEntrance.QTroupeFrameDelay),
            LTroupeWaveDefault = qTroupeEntrance.QTroupeWaveDefault,
            LTroupeSectionPalette = QTroupeValueRead(qTroupeEntrance.QTroupeSectionPalette, "Cadroue"),
            LTroupeRetryStatus = qTroupeEntrance.QTroupeRetryStatus,
            LTroupeRetryMaximum = (uint)Math.Round(qTroupeEntrance.QTroupeRetryMaximum),
        };

    internal static (string DefaultRoot, string EffectiveRoot) QTroupeLocationApply(
        QTroupeEntrance qTroupeEntrance, LTroupeLocationReply lTroupeReply, Func<string, string> lTroupePhrase)
    {
        if (!lTroupeReply.LTroupePresence)
        {
            qTroupeEntrance.QTroupeDefaultPath = string.Empty;
            qTroupeEntrance.QTroupeLocationDetail = string.IsNullOrWhiteSpace(lTroupeReply.LTroupeDetail)
                ? QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Workspace", "Workspace")
                : lTroupeReply.LTroupeDetail;
            qTroupeEntrance.QTroupeClearState = false;
            qTroupeEntrance.QTroupeResetState = false;
            qTroupeEntrance.QTroupeDeleteState = false;
            return (string.Empty, string.Empty);
        }

        LTroupeLocation lTroupeLocation = lTroupeReply.LTroupeLocation;
        string lTroupeRoot = QTroupePathFormat(string.IsNullOrWhiteSpace(lTroupeLocation.LTroupeEffectiveRoot)
            ? lTroupeLocation.LTroupeDefaultRoot
            : lTroupeLocation.LTroupeEffectiveRoot);
        string lTroupeDefault = QTroupePathFormat(lTroupeLocation.LTroupeDefaultRoot);
        string lTroupeDetail = !lTroupeLocation.LTroupeApplyStatus
            ? QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.System.WorkspaceUnapplied",
                "Apply workspace location before running maintenance.")
            : lTroupeLocation.LTroupeRunningStatus
                ? QTroupePanel.QTroupePhraseRead(
                    lTroupePhrase, "Options.System.WorkspaceRunning", "The workspace still has running work.")
                : string.Empty;
        string lTroupeDefaultTemplate =
            QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Options.System.DefaultPath", "Blank uses the default: {0}");
        qTroupeEntrance.QTroupeDefaultPath = string.Format(
            CultureInfo.CurrentCulture, lTroupeDefaultTemplate, lTroupeDefault);
        qTroupeEntrance.QTroupeLocationDetail = lTroupeDetail;
        qTroupeEntrance.QTroupeClearState = lTroupeLocation.LTroupeApplyStatus;
        qTroupeEntrance.QTroupeResetState =
            lTroupeLocation.LTroupeApplyStatus && !lTroupeLocation.LTroupeRunningStatus;
        qTroupeEntrance.QTroupeDeleteState = lTroupeLocation.LTroupeApplyStatus;
        return (lTroupeLocation.LTroupeDefaultRoot, lTroupeRoot);
    }

    internal static string QTroupeCleanupFormat(
        LTroupeCleanupReply lTroupeReply, Func<string, string> lTroupePhrase)
    {
        if (lTroupeReply.LTroupeVerdict is not (LTroupeVerdict.LTroupeAcceptance or LTroupeVerdict.LTroupeStasis))
        {
            return string.IsNullOrWhiteSpace(lTroupeReply.LTroupeDetail)
                ? QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Failed", "Failed")
                : lTroupeReply.LTroupeDetail;
        }

        if (!lTroupeReply.LTroupePresence)
        {
            return QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Finished", "Finished");
        }

        LTroupeCleanup lTroupeCleanup = lTroupeReply.LTroupeCleanup;
        return lTroupeCleanup.LTroupeResultVerb switch
        {
            LTroupeVerb.LTroupeVerbRestoration => QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Options.System.WorkspaceReset", "The workspace was reset."),
            LTroupeVerb.LTroupeVerbDeletion => string.Format(
                CultureInfo.CurrentCulture,
                QTroupePanel.QTroupePhraseRead(
                    lTroupePhrase, "Options.System.FileRecordsRemoved", "{0} file record(s) removed."),
                lTroupeCleanup.LTroupeRemovedCount),
            _ => string.Format(
                CultureInfo.CurrentCulture,
                QTroupePanel.QTroupePhraseRead(
                    lTroupePhrase, "Options.System.WorkRecordsRemoved", "{0} work record(s) removed."),
                lTroupeCleanup.LTroupeRemovedCount),
        };
    }

    internal static string QTroupeTabFormat(ObservableCollection<QTroupeTabItem> lTroupeItems) =>
        string.Join(",", lTroupeItems.Where(lTroupeItem => lTroupeItem.QTroupeTabState)
            .Select(lTroupeItem => lTroupeItem.QTroupeTabKey));

    internal static void QTroupeTabSync(
        QTroupeEntrance qTroupeEntrance, Func<string, string> lTroupePhrase)
    {
        string[] lTroupeLabels = qTroupeEntrance.QTroupeTabList
            .Where(lTroupeItem => lTroupeItem.QTroupeTabState)
            .Select(lTroupeItem => lTroupeItem.QTroupeTabLabel)
            .ToArray();
        qTroupeEntrance.QTroupePickerState = lTroupeLabels.Length == 0;
        qTroupeEntrance.QTroupeStartupSummary = lTroupeLabels.Length == 0
            ? QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Options.Startup.NoTab", "No tab chosen")
            : string.Join(", ", lTroupeLabels);
    }

    internal static string QTroupeStorageFormat(
        string lTroupeStorageKey, string lTroupeEffectiveRoot, Func<string, string> lTroupePhrase)
    {
        if (string.Equals(lTroupeStorageKey, "workspace", StringComparison.OrdinalIgnoreCase))
        {
            string lTroupeRecordPath = string.IsNullOrWhiteSpace(lTroupeEffectiveRoot)
                ? "records"
                : lTroupeEffectiveRoot.TrimEnd('\\', '/') + @"\records";
            return string.Format(
                CultureInfo.CurrentCulture,
                QTroupePanel.QTroupePhraseRead(
                    lTroupePhrase,
                    "Options.System.FileRecordWorkspace",
                    "File records are saved in {0}."),
                lTroupeRecordPath);
        }

        return QTroupePanel.QTroupePhraseRead(
            lTroupePhrase,
            "Options.System.FileRecordBeside",
            "File records are saved next to each media file.");
    }

    internal static string QTroupeFaultRead(string? lTroupeDetail, Func<string, string> lTroupePhrase) =>
        string.IsNullOrWhiteSpace(lTroupeDetail)
            ? QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.Save.FailedMessage",
                "Cadroue could not write your settings to disk, so the change may be lost when you close the program.")
            : lTroupeDetail;

    internal static string QTroupeFaultRead(LTroupeCommitReply lTroupeReply, Func<string, string> lTroupePhrase)
    {
        string lTroupeDetail = lTroupeReply.LTroupeCommitReading.LTroupeApplyDetail;
        return lTroupeReply.LTroupeCommitReading.LTroupeApplyKind switch
        {
            LTroupeApplyKind.LTroupeApplyOccupancy => string.Format(
                CultureInfo.CurrentCulture,
                QTroupePanel.QTroupePhraseRead(
                    lTroupePhrase,
                    "Options.System.WorkspaceOccupied",
                    "The folder {0} already contains files, so the workspace was not moved."),
                lTroupeDetail),
            _ => QTroupeFaultRead(lTroupeDetail, lTroupePhrase),
        };
    }

    internal static string QTroupePaletteFormat(
        LSpectrumVerdict lTroupeVerdict, Func<string, string> lTroupePhrase) =>
        lTroupeVerdict switch
        {
            LSpectrumVerdict.LSpectrumRefusalReservation => QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.Timeline.ReservedPalette",
                "A palette name cannot start with a dot. Rename it in the file and load it again."),
            LSpectrumVerdict.LSpectrumRefusalStorage => QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.Timeline.PaletteCopyFailed",
                "The palette file could not be copied into the workspace."),
            _ => QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.Timeline.InvalidPalette",
                "That file is not a palette. It needs a name and at least one colour."),
        };

    internal static string QTroupeRemoveFormat(
        QTroupePaletteItem lTroupeItem, Func<string, string> lTroupePhrase)
    {
        string lTroupeTemplate = lTroupeItem.QTroupePaletteStock
            ? QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.Timeline.RemoveBuiltInConfirm",
                "Remove the built-in palette '{0}' from the list?")
            : QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.Timeline.RemoveWorkspaceConfirm",
                "Delete the palette '{0}' from the workspace? Its JSON file is removed.");
        return string.Format(CultureInfo.CurrentCulture, lTroupeTemplate, lTroupeItem.QTroupePaletteLabel);
    }

    internal static string QTroupeReplyFormat(
        string lTroupeDetail, Func<string, string> lTroupePhrase) =>
        string.IsNullOrWhiteSpace(lTroupeDetail)
            ? QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Failed", "Failed")
            : lTroupeDetail;

    internal static string QTroupeMediaFormat(
        string lTroupeFolder, (bool Program, bool Library) lTroupeResult, Func<string, string> lTroupePhrase)
    {
        if (string.IsNullOrWhiteSpace(lTroupeFolder))
        {
            return QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Options.System.FFmpegBlank", "Uses FFmpeg from the system PATH.");
        }

        if (lTroupeResult.Program && lTroupeResult.Library)
        {
            return QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.System.FFmpegReady",
                "ffmpeg.exe and the playback libraries were found. Restart to apply playback.");
        }

        if (lTroupeResult.Program)
        {
            return QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.System.FFmpegProgramOnly",
                "ffmpeg.exe was found. The playback libraries were not, so playback stays on PATH.");
        }

        return lTroupeResult.Library
            ? QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.System.FFmpegLibraryOnly",
                "The playback libraries were found, but ffmpeg.exe was not, so exporting stays on PATH.")
            : QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.System.FFmpegMissing",
                "Neither ffmpeg.exe nor the playback libraries were found here. PATH is used instead.");
    }

    internal static string QTroupeSizeFormat(long qTroupeSize)
    {
        long qTroupeTotal = Math.Max(0L, qTroupeSize);
        double qTroupeValue = qTroupeTotal;
        int qTroupeUnit = 0;
        while (qTroupeValue >= 1024 && qTroupeUnit < 4)
        {
            qTroupeValue /= 1024;
            qTroupeUnit++;
        }

        return qTroupeUnit switch
        {
            0 => string.Format(CultureInfo.CurrentCulture, "{0} B", qTroupeTotal),
            1 => string.Format(CultureInfo.CurrentCulture, "{0:0.##} KB", qTroupeValue),
            2 => string.Format(CultureInfo.CurrentCulture, "{0:0.##} MB", qTroupeValue),
            3 => string.Format(CultureInfo.CurrentCulture, "{0:0.##} GB", qTroupeValue),
            _ => string.Format(CultureInfo.CurrentCulture, "{0:0.##} TB", qTroupeValue),
        };
    }

    internal static string QTroupeSliderFormat(double lTroupeValue, string lTroupeUnit) =>
        ((uint)Math.Round(lTroupeValue)).ToString(CultureInfo.InvariantCulture) + lTroupeUnit;

    private static string QTroupeValueRead(string? lTroupeValue, string lTroupeDefault) =>
        string.IsNullOrWhiteSpace(lTroupeValue) ? lTroupeDefault : lTroupeValue;

    private static string QTroupePathFormat(string lTroupePath) =>
        lTroupePath.StartsWith(@"\\?\UNC\", StringComparison.OrdinalIgnoreCase)
            ? @"\\" + lTroupePath.Substring(8)
            : lTroupePath.StartsWith(@"\\?\", StringComparison.Ordinal)
                ? lTroupePath.Substring(4)
                : lTroupePath;
}
