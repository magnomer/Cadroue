using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QIgnitionAnnex
{
    internal static string? QIgnitionSceneRead(
        LDioramaPrepareReply lIgnitionStage, LDioramaRestoreReply? lIgnitionOutcome,
        Func<string, string> lIgnitionPhrase) =>
        lIgnitionStage.LDioramaVerdict switch
        {
            LDioramaVerdict.LDioramaAbsence => null,
            LDioramaVerdict.LDioramaAcceptance => lIgnitionOutcome is { LDioramaAcceptance: false } lIgnitionReply
                ? string.Format(lIgnitionPhrase("Startup.Fault.SessionRestore"), lIgnitionReply.LDioramaReason)
                : null,
            _ => string.Format(lIgnitionPhrase("Startup.Fault.SessionRead"), lIgnitionStage.LDioramaDetail),
        };

    internal static string? QIgnitionNoticeRead(LDioramaReply lIgnitionReply, Func<string, string> lIgnitionPhrase) =>
        lIgnitionReply.LDioramaVerdict == LDioramaVerdict.LDioramaAcceptance
            ? null : string.Format(lIgnitionPhrase("Startup.Fault.SessionSave"), lIgnitionReply.LDioramaDetail);

    internal static string QIgnitionRepairFormat(
        LTroupeNotice lIgnitionNotice, Func<string, string> lIgnitionPhrase) =>
        string.Format(lIgnitionPhrase("Startup.Repair.Limitation"), lIgnitionNotice.LTroupeNoticeDetail);

    internal static string QIgnitionLibraryRead(LChandlerStatusReply lIgnitionReply) =>
        lIgnitionReply.LChandlerPresence && lIgnitionReply.LChandlerStatus.LChandlerLibraryPresence
            ? lIgnitionReply.LChandlerStatus.LChandlerLibraryFolder
            : string.Empty;

    internal static string QIgnitionLinkFormat(
        string lIgnitionTarget, string lIgnitionFault, Func<string, string> lIgnitionPhrase)
    {
        bool lIgnitionLinkFlag = lIgnitionTarget.StartsWith("http://", StringComparison.OrdinalIgnoreCase)
            || lIgnitionTarget.StartsWith("https://", StringComparison.OrdinalIgnoreCase);
        return string.Format(
            lIgnitionPhrase(lIgnitionLinkFlag ? "About.Error.Open" : "About.Error.NoticeOpen"),
            lIgnitionTarget, lIgnitionFault);
    }

    internal static QSpyglassCaption QIgnitionMonitorBuild(Func<string, string> lIgnitionPhrase) =>
        new(lIgnitionPhrase("NormalizePreview.Window.Title"), lIgnitionPhrase("NormalizePreview.Close"),
            lIgnitionPhrase("NormalizePreview.Before"), lIgnitionPhrase("NormalizePreview.After"),
            lIgnitionPhrase("NormalizePreview.BeforeSelect"), lIgnitionPhrase("NormalizePreview.AfterSelect"),
            lIgnitionPhrase("NormalizePreview.Unavailable"), lIgnitionPhrase("NormalizePreview.ZoomIn"),
            lIgnitionPhrase("NormalizePreview.ZoomOut"), lIgnitionPhrase("NormalizePreview.Empty"),
            lIgnitionPhrase("NormalizePreview.Loading"), lIgnitionPhrase("NormalizePreview.Updating"));

    internal static bool QIgnitionModeCheck(string lIgnitionMode) =>
        string.Equals(lIgnitionMode, "default_tab", StringComparison.OrdinalIgnoreCase)
        || string.Equals(lIgnitionMode, "DefaultTab", StringComparison.OrdinalIgnoreCase);

    internal static LQuireKind[] QIgnitionTabsRead(string lIgnitionTabs)
    {
        if (string.IsNullOrWhiteSpace(lIgnitionTabs)) { return []; }
        List<LQuireKind> lIgnitionKinds = [];
        foreach (string lIgnitionEntry in lIgnitionTabs.Split(
            [',', ';'], StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries))
        {
            LQuireKind? lIgnitionKind = lIgnitionEntry.ToLowerInvariant() switch
            {
                "split" => LQuireKind.LQuireKindDivision,
                "edit" => LQuireKind.LQuireKindEdit,
                "fix" => LQuireKind.LQuireKindFix,
                "audio" => LQuireKind.LQuireKindAudio,
                "convert" => LQuireKind.LQuireKindConversion,
                "merge" => LQuireKind.LQuireKindMerger,
                "channel" => LQuireKind.LQuireKindChannel,
                "worklist" or "batch" => LQuireKind.LQuireKindBatch,
                _ => null,
            };
            if (lIgnitionKind is { } lIgnitionValue) { lIgnitionKinds.Add(lIgnitionValue); }
        }
        return [.. lIgnitionKinds];
    }

    internal static QIgnitionFaultReader QIgnitionFaultBuild(Func<string, string?> lIgnitionLookup) =>
        (qIgnitionMode, qIgnitionCode, qIgnitionKey, qIgnitionSymbol, qIgnitionVisibility, qIgnitionDetail) =>
            QIgnitionFaultFormat(
                lIgnitionLookup, qIgnitionMode, qIgnitionCode, qIgnitionKey,
                qIgnitionSymbol, qIgnitionVisibility, qIgnitionDetail);

    internal static string QIgnitionFaultFormat(
        Func<string, string?> lIgnitionLookup,
        QIgnitionFaultMode qIgnitionMode,
        int qIgnitionCode,
        string qIgnitionKey,
        string? qIgnitionSymbol,
        bool qIgnitionVisibility,
        string qIgnitionDetail)
    {
        if (qIgnitionMode == QIgnitionFaultMode.QIgnitionFaultSummary)
        {
            if (qIgnitionVisibility)
            {
                string? qIgnitionSummary = lIgnitionLookup(qIgnitionKey + ".simple");
                if (!string.IsNullOrWhiteSpace(qIgnitionSummary))
                {
                    string? qIgnitionAction = lIgnitionLookup(qIgnitionKey + ".action");
                    return !string.IsNullOrWhiteSpace(qIgnitionAction)
                        ? $"{qIgnitionSummary} {qIgnitionAction}"
                        : qIgnitionSummary;
                }
            }

            string qIgnitionTail = QIgnitionDetailShorten(qIgnitionDetail);
            return qIgnitionTail.Length > 0
                ? $"FFmpeg (exit {qIgnitionCode}): {qIgnitionTail}"
                : $"FFmpeg (exit {qIgnitionCode})";
        }

        if (qIgnitionMode == QIgnitionFaultMode.QIgnitionFaultSweep)
        {
            string? qIgnitionBody = lIgnitionLookup(
                qIgnitionKey + (qIgnitionVisibility ? ".simple" : ".technical"));
            return !string.IsNullOrWhiteSpace(qIgnitionBody)
                ? $"{qIgnitionBody} (exit {qIgnitionCode})"
                : $"FFmpeg (exit {qIgnitionCode})";
        }

        string qIgnitionLabel = !string.IsNullOrWhiteSpace(qIgnitionSymbol)
            ? $" {qIgnitionSymbol}" : string.Empty;
        string? qIgnitionMessage = lIgnitionLookup(qIgnitionKey + ".technical");
        string qIgnitionHeader = !string.IsNullOrWhiteSpace(qIgnitionMessage)
            ? $"{qIgnitionMessage} (exit {qIgnitionCode}{qIgnitionLabel})"
            : $"FFmpeg (exit {qIgnitionCode}{qIgnitionLabel})";
        return !string.IsNullOrWhiteSpace(qIgnitionDetail)
            ? $"{qIgnitionHeader}\n{qIgnitionDetail}"
            : qIgnitionHeader;
    }

    private static string QIgnitionDetailShorten(string qIgnitionDetail)
    {
        if (string.IsNullOrWhiteSpace(qIgnitionDetail)) { return string.Empty; }
        string qIgnitionLine = string.Empty;
        foreach (string qIgnitionPart in qIgnitionDetail.Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries))
        {
            string qIgnitionItem = qIgnitionPart.Trim();
            if (qIgnitionItem.Length > 0) { qIgnitionLine = qIgnitionItem; }
        }
        return qIgnitionLine.Length > 200 ? qIgnitionLine.Substring(0, 197) + "..." : qIgnitionLine;
    }
}
