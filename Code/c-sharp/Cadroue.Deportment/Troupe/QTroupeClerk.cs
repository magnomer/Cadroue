using System.Globalization;
using System.Linq;
using Cadroue.Capsule;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QTroupeClerk
{
    internal static string QTroupeLabelFormat(
        LChandlerMode lTroupeMode, bool lTroupePresence, Func<string, string> lTroupePhrase) =>
        lTroupeMode == LChandlerMode.LChandlerFlyleafMode
            ? QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                lTroupePresence ? "Options.System.ReinstallFlyleaf" : "Options.System.InstallFlyleaf",
                lTroupePresence ? "Reinstall Local Flyleaf" : "Install Local Flyleaf")
            : QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                lTroupePresence ? "Options.System.ReinstallMpv" : "Options.System.DownloadMpv",
                lTroupePresence ? "Reinstall MPV" : "Install MPV");

    internal static string QTroupeTitleFormat(LChandlerMode lTroupeMode, Func<string, string> lTroupePhrase) =>
        lTroupeMode == LChandlerMode.LChandlerFlyleafMode
            ? QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Options.System.LocalFlyleaf", "Local Flyleaf")
            : QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Options.System.LocalMpv", "MPV");

    internal static string QTroupeSuccessFormat(LChandlerMode lTroupeMode, Func<string, string> lTroupePhrase) =>
        lTroupeMode == LChandlerMode.LChandlerFlyleafMode
            ? QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Flyleaf.Local.Install.Completed", "Local Flyleaf was installed.")
            : QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Mpv.Local.Install.Completed", "MPV was installed.");

    internal static string QTroupeFailureFormat(
        LChandlerMode lTroupeMode, string lTroupeDetail, Func<string, string> lTroupePhrase)
    {
        string lTroupeReason = QTroupeView.QTroupeReplyFormat(lTroupeDetail, lTroupePhrase);
        string lTroupeTemplate = lTroupeMode == LChandlerMode.LChandlerFlyleafMode
            ? QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Flyleaf.Local.Install.Failed", "Local Flyleaf installation failed.\n\n{0}")
            : QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Mpv.Local.Install.Failed", "Local mpv download failed.\n\n{0}");
        return string.Format(CultureInfo.CurrentCulture, lTroupeTemplate, lTroupeReason);
    }

    internal static void QTroupeEngineApply(
        QTroupeEntrance qTroupeEntrance,
        LChandlerMode lTroupeMode,
        LChandlerStatusReply lTroupeReply,
        Func<string, string> lTroupePhrase) =>
        QTroupeEngineApply(
            qTroupeEntrance,
            lTroupeMode,
            lTroupeReply.LChandlerPresence && lTroupeReply.LChandlerStatus.LChandlerInstalledFlag,
            lTroupeReply.LChandlerPresence && lTroupeReply.LChandlerStatus.LChandlerRunningFlag,
            lTroupeReply.LChandlerPresence ? lTroupeReply.LChandlerStatus.LChandlerRatio : 0,
            lTroupePhrase);

    internal static void QTroupeEngineApply(
        QTroupeEntrance qTroupeEntrance,
        LChandlerMode lTroupeMode,
        bool lTroupePresence,
        bool lTroupeRunning,
        double lTroupeRatio,
        Func<string, string> lTroupePhrase)
    {
        QTroupeEngine qTroupeEngine = qTroupeEntrance.QTroupeEngine;
        string lTroupeLabel = QTroupeLabelFormat(lTroupeMode, lTroupePresence, lTroupePhrase);
        if (lTroupeMode == LChandlerMode.LChandlerFlyleafMode)
        {
            qTroupeEngine.QTroupeFlyleafLabel = lTroupeLabel;
            qTroupeEngine.QTroupeFlyleafRunning = lTroupeRunning;
            qTroupeEngine.QTroupeFlyleafState = !lTroupeRunning;
            qTroupeEngine.QTroupeFlyleafRatio = lTroupeRatio;
            return;
        }

        qTroupeEngine.QTroupeSystemLabel = lTroupeLabel;
        qTroupeEngine.QTroupeSystemRunning = lTroupeRunning;
        qTroupeEngine.QTroupeSystemState = !lTroupeRunning;
        qTroupeEngine.QTroupeSystemRatio = lTroupeRatio;
        QTroupeSystemEnable(qTroupeEntrance, lTroupePresence);
    }

    internal static void QTroupeRatioApply(
        QTroupeEntrance qTroupeEntrance, LChandlerMode lTroupeMode, double lTroupeRatio)
    {
        QTroupeEngine qTroupeEngine = qTroupeEntrance.QTroupeEngine;
        if (lTroupeMode == LChandlerMode.LChandlerFlyleafMode)
        {
            qTroupeEngine.QTroupeFlyleafRunning = true;
            qTroupeEngine.QTroupeFlyleafState = false;
            qTroupeEngine.QTroupeFlyleafRatio = lTroupeRatio;
            return;
        }

        qTroupeEngine.QTroupeSystemRunning = true;
        qTroupeEngine.QTroupeSystemState = false;
        qTroupeEngine.QTroupeSystemRatio = lTroupeRatio;
    }

    internal static void QTroupeSystemEnable(QTroupeEntrance qTroupeEntrance, bool lTroupePresence)
    {
        if (qTroupeEntrance.QTroupeEngineList.FirstOrDefault(lTroupeItem =>
                string.Equals(lTroupeItem.QTroupeOptionKey, "mpv", StringComparison.OrdinalIgnoreCase))
            is { } lTroupeOption)
        {
            lTroupeOption.QTroupeOptionState = lTroupePresence;
        }

        if (!lTroupePresence
            && string.Equals(qTroupeEntrance.QTroupePreviewEngine, "mpv", StringComparison.OrdinalIgnoreCase))
        {
            qTroupeEntrance.QTroupePreviewEngine = "flyleaf";
        }
    }

    internal static LChandlerMode QTroupeModeRead(string? lTroupeKey) =>
        string.Equals(lTroupeKey, "system", StringComparison.OrdinalIgnoreCase)
            ? LChandlerMode.LChandlerSystemMode
            : LChandlerMode.LChandlerFlyleafMode;

    internal static LRoverSheet QTroupeFolderBuild(
        string lTroupeKey, string lTroupeFallback, string lTroupeFolder, Func<string, string> lTroupePhrase) =>
        new(LRoverKind.LRoverKindFolder,
            QTroupePanel.QTroupePhraseRead(lTroupePhrase, lTroupeKey, lTroupeFallback),
            string.Empty, lTroupeFolder.Trim(), string.Empty, string.Empty);

    internal static LRoverSheet QTroupeSheetBuild(
        LRoverKind lTroupeKind, string lTroupeTitle, string lTroupeFolder, string lTroupeFile,
        Func<string, string> lTroupePhrase) =>
        new(lTroupeKind, lTroupeTitle,
            QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Options.Timeline.JsonFilter", "Palette JSON (*.json)|*.json"),
            lTroupeFolder, lTroupeFile, ".json");

    internal static QTroupePaletteItem? QTroupePaletteFind(
        IEnumerable<QTroupePaletteItem> lTroupeList, string? lTroupeKey) =>
        string.IsNullOrWhiteSpace(lTroupeKey)
            ? null
            : lTroupeList.FirstOrDefault(lTroupeEntry =>
                lTroupeEntry.QTroupePaletteRemoval
                && string.Equals(lTroupeEntry.QTroupePaletteKey, lTroupeKey, StringComparison.OrdinalIgnoreCase));

    internal static string? QTroupeFaultCheck(LTroupeCommitReply lTroupeReply, Func<string, string> lTroupePhrase)
    {
        if (lTroupeReply.LTroupeVerdict == LTroupeVerdict.LTroupeRefusalWork)
            return QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.System.WorkspaceRunning",
                "The workspace still has running work. Stop it before clearing.");
        if (lTroupeReply.LTroupeVerdict is not (LTroupeVerdict.LTroupeAcceptance or LTroupeVerdict.LTroupeStasis))
            return QTroupeView.QTroupeFaultRead(lTroupeReply.LTroupeDetail, lTroupePhrase);
        if (lTroupeReply.LTroupePresence && lTroupeReply.LTroupeCommitReading.LTroupeApplyKind
                is not (LTroupeApplyKind.LTroupeApplyOmission or LTroupeApplyKind.LTroupeApplyCompletion))
            return QTroupeView.QTroupeFaultRead(lTroupeReply, lTroupePhrase);
        return null;
    }

    internal static string QTroupeRecordRead(string lTroupeEffectiveRoot) =>
        string.IsNullOrWhiteSpace(lTroupeEffectiveRoot)
            ? string.Empty
            : lTroupeEffectiveRoot.TrimEnd('\\', '/') + @"\records";

    internal static (string Title, string Message) QTroupeRestartBuild(Func<string, string> lTroupePhrase) =>
        (QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Options.Language.RestartTitle", "Restart required"),
            QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.Language.RestartMessage",
                "Restart Cadroue to apply the selected language throughout the interface."));

    internal static (string Title, string Message, string Confirm, string Cancel) QTroupeCleanupBuild(
        LTroupeVerb lTroupeVerb, string lTroupeEffectiveRoot, Func<string, string> lTroupePhrase)
    {
        string lTroupeCancelLabel = QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Cancel", "Cancel");
        if (lTroupeVerb == LTroupeVerb.LTroupeVerbRestoration)
        {
            string lTroupeTitle = QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Options.System.ClearWorkspaceTitle", "Reset workspace");
            string lTroupeBody = string.Format(
                CultureInfo.CurrentCulture,
                QTroupePanel.QTroupePhraseRead(
                    lTroupePhrase,
                    "Options.System.ClearWorkspaceConfirm",
                    "Reset the workspace at {0} to a fresh state? This cannot be undone."),
                lTroupeEffectiveRoot);
            return (lTroupeTitle, lTroupeBody,
                QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Reset", "Reset"), lTroupeCancelLabel);
        }

        if (lTroupeVerb == LTroupeVerb.LTroupeVerbDeletion)
        {
            string lTroupeTitle = QTroupePanel.QTroupePhraseRead(
                lTroupePhrase, "Options.System.ClearFileRecord", "Clear file records");
            string lTroupeBody = string.Format(
                CultureInfo.CurrentCulture,
                QTroupePanel.QTroupePhraseRead(
                    lTroupePhrase,
                    "Options.System.ClearFileRecordConfirm",
                    "Delete every .cad file record stored in the workspace?\n\n{0}\n\nThis cannot be undone."),
                QTroupeRecordRead(lTroupeEffectiveRoot));
            return (lTroupeTitle, lTroupeBody,
                QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Delete", "Delete"), lTroupeCancelLabel);
        }

        string lTroupeDoneTitle = QTroupePanel.QTroupePhraseRead(
            lTroupePhrase, "Options.System.ClearDoneTitle", "Clear work records");
        string lTroupeDoneBody = string.Format(
            CultureInfo.CurrentCulture,
            QTroupePanel.QTroupePhraseRead(
                lTroupePhrase,
                "Options.System.ClearDoneConfirm",
                "Delete every work record in {0} except the ones currently being processed? This cannot be undone."),
            lTroupeEffectiveRoot);
        return (lTroupeDoneTitle, lTroupeDoneBody,
            QTroupePanel.QTroupePhraseRead(lTroupePhrase, "Terms.Delete", "Delete"), lTroupeCancelLabel);
    }
}
