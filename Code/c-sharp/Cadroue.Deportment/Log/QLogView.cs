using System.Collections.ObjectModel;
using System.Globalization;
using System.IO;
using System.Text;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QLogView
{
    internal const int QLogRowMaximum = 5000;
    internal const double QLogRowHeight = 26;

    private static readonly (QLogKind Kind, string Phrase) QLogDefaultCategory =
        (QLogKind.QLogKindInfo, "Log.Category.Info");

    private static readonly (QLogKind Kind, string Phrase)[] QLogCategories =
    [
        QLogDefaultCategory,
        (QLogKind.QLogKindLoading, "Log.Category.Loading"),
        (QLogKind.QLogKindCaution, "Log.Category.Warning"),
        (QLogKind.QLogKindFault, "Log.Category.Error"),
        (QLogKind.QLogKindInteraction, "Log.Category.Interaction"),
        (QLogKind.QLogKindUi, "Log.Category.Interface"),
        (QLogKind.QLogKindWork, "Log.Category.Work"),
        (QLogKind.QLogKindMedia, "Log.Category.Ffmpeg"),
    ];

    internal static IReadOnlyList<(QLogKind Kind, string Phrase)> QLogCategoriesRead() => QLogCategories;

    internal static QLogKind QLogKindRead(LDiaryKind lDiaryKind) =>
        lDiaryKind switch
        {
            LDiaryKind.LDiaryKindLoading => QLogKind.QLogKindLoading,
            LDiaryKind.LDiaryKindCaution => QLogKind.QLogKindCaution,
            LDiaryKind.LDiaryKindFault => QLogKind.QLogKindFault,
            LDiaryKind.LDiaryKindInteraction => QLogKind.QLogKindInteraction,
            LDiaryKind.LDiaryKindUi => QLogKind.QLogKindUi,
            LDiaryKind.LDiaryKindWork => QLogKind.QLogKindWork,
            LDiaryKind.LDiaryKindMedia => QLogKind.QLogKindMedia,
            _ => QLogKind.QLogKindInfo,
        };

    internal static QLogRow QLogRowCreate(
        int qLogNumber, LDiaryRow lDiaryRow, Func<string, string> qLogPhrase, QIgnitionFaultReader qLogFault)
    {
        string qLogTime = DateTimeOffset
            .FromUnixTimeMilliseconds((long)lDiaryRow.LDiaryRowTime)
            .ToLocalTime()
            .ToString("HH:mm:ss.fff", CultureInfo.InvariantCulture);
        QLogKind qLogKind = QLogKindRead(lDiaryRow.LDiaryRowKind);
        string qLogDetail = lDiaryRow.LDiaryRowExit is { } qLogExit
            ? qLogFault(
                QIgnitionFaultMode.QIgnitionFaultDetail,
                qLogExit.LDiaryExitCode,
                qLogExit.LDiaryExitKey,
                qLogExit.LDiaryExitSymbol,
                qLogExit.LDiaryExitVisibility,
                lDiaryRow.LDiaryRowDetail ?? string.Empty)
            : lDiaryRow.LDiaryRowDetail ?? string.Empty;
        string qLogSpan = lDiaryRow.LDiaryRowSpan is double qLogDuration
            ? QLogSpanFormat(qLogDuration)
            : string.Empty;
        return QLogRowBuild(
            qLogNumber, qLogTime, qLogKind, lDiaryRow.LDiaryRowSummary, qLogDetail, qLogSpan, qLogPhrase);
    }

    internal static QLogRow QLogRowToggle(QLogRow qLogRow, Func<string, string> qLogPhrase)
    {
        bool qLogExpandState = !qLogRow.QLogExpandState;
        return qLogRow with
        {
            QLogExpandState = qLogExpandState,
            QLogChipLabel = QLogChipBuild(qLogExpandState, qLogPhrase),
        };
    }

    internal static List<QLogRow> QLogContentParse(
        string qLogContent, ref int qLogCounter, Func<string, string> qLogPhrase)
    {
        List<QLogRow> qLogRows = [];
        StringBuilder qLogDetail = new();
        (string Time, QLogKind Kind, string Summary, string Span)? qLogDraft = null;
        int qLogOffset = 0;
        while (QLogLineRead(qLogContent.AsSpan(), ref qLogOffset, out ReadOnlySpan<char> qLogSpan))
        {
            if (qLogDraft is not null && qLogSpan.StartsWith("  ", StringComparison.Ordinal))
            {
                if (qLogDetail.Length > 0) { _ = qLogDetail.AppendLine(); }
                _ = qLogDetail.Append(qLogSpan.Slice(2));
                continue;
            }

            if (qLogDraft is { } qLogPendingItem)
            {
                qLogRows.Add(QLogEntryCommit(++qLogCounter, qLogPendingItem, qLogDetail, qLogPhrase));
                qLogDraft = null;
            }

            if (qLogSpan.IsWhiteSpace()) { continue; }
            qLogDraft = QLogLineParse(qLogSpan.ToString());
        }

        if (qLogDraft is { } qLogTailItem)
        {
            qLogRows.Add(QLogEntryCommit(++qLogCounter, qLogTailItem, qLogDetail, qLogPhrase));
        }

        return qLogRows;
    }

    internal static string QLogEntriesFormat(IReadOnlyList<QLogRow> qLogEntries)
    {
        StringBuilder qLogOutput = new();
        foreach (QLogRow qLogEntry in qLogEntries)
        {
            string qLogKind = QLogTokenRead(qLogEntry.QLogRowKind);
            _ = qLogOutput.Append(qLogEntry.QLogRowTime)
                .Append("  ")
                .Append(qLogKind.PadRight(11))
                .Append("  ")
                .Append(qLogEntry.QLogRowSummary);
            if (qLogEntry.QLogRowSpan.Length > 0)
            { _ = qLogOutput.Append(" — ").Append(qLogEntry.QLogRowSpan); }
            _ = qLogOutput.AppendLine();
            if (qLogEntry.QLogDetailState)
            {
                int qLogOffset = 0;
                while (QLogLineRead(qLogEntry.QLogRowDetail.AsSpan(), ref qLogOffset, out ReadOnlySpan<char> qLogLine))
                {
                    if (!qLogLine.IsWhiteSpace())
                    { _ = qLogOutput.Append("  ").Append(qLogLine).AppendLine(); }
                }
            }
        }

        return qLogOutput.ToString();
    }

    internal static List<QLogFile> QLogFilesBuild(
        IReadOnlyList<LDiaryFile> qLogFiles, Func<string, string> qLogPhrase)
    {
        List<QLogFile> qLogItems = [new(string.Empty, qLogPhrase("Log.File.Current"), true)];
        foreach (LDiaryFile qLogFile in qLogFiles)
        {
            qLogItems.Add(new(
                qLogFile.LDiaryFilePath, Path.GetFileNameWithoutExtension(qLogFile.LDiaryFileName), false));
        }

        return qLogItems;
    }

    internal static int QLogIndexFind(IReadOnlyList<QLogFile> qLogFiles, string qLogSelectedPath)
    {
        int qLogIndex = 0;
        foreach (QLogFile qLogFile in qLogFiles)
        {
            if (string.Equals(qLogFile.QLogFilePath, qLogSelectedPath, StringComparison.OrdinalIgnoreCase))
            {
                return qLogIndex;
            }

            qLogIndex++;
        }

        return -1;
    }

    internal static string QLogCaptionBuild(HashSet<QLogKind> qLogSelection, Func<string, string> qLogPhrase)
    {
        if (qLogSelection.Count == 0 || qLogSelection.Count == QLogCategories.Length)
        { return qLogPhrase("Log.Category.All"); }
        return string.Join(", ", QLogCategories
            .Where(qLogItem => qLogSelection.Contains(qLogItem.Kind))
            .Select(qLogItem => qLogPhrase(qLogItem.Phrase)));
    }

    internal static void QLogExcessRemove(List<QLogRow> qLogEntries, ObservableCollection<QLogRow> qLogRowList)
    {
        int qLogExcess = qLogEntries.Count - QLogRowMaximum;
        if (qLogExcess <= 0) { return; }
        int qLogCutoff = qLogEntries.ElementAtOrDefault(qLogExcess - 1).QLogRowNumber;
        qLogEntries.RemoveRange(0, qLogExcess);
        while (qLogRowList.Count > 0 && qLogRowList.FirstOrDefault().QLogRowNumber <= qLogCutoff)
        {
            qLogRowList.RemoveAt(0);
        }
    }

    internal static string QLogChipBuild(bool qLogExpandState, Func<string, string> qLogPhrase) =>
        qLogPhrase("Log.Button.Details") + (qLogExpandState ? "  ▴" : "  ▾");

    private static QLogRow QLogRowBuild(
        int qLogNumber,
        string qLogTime,
        QLogKind qLogKind,
        string qLogSummary,
        string qLogDetail,
        string qLogSpan,
        Func<string, string> qLogPhrase) =>
        new(
            qLogNumber,
            qLogTime,
            qLogKind,
            qLogPhrase(QLogPhraseFind(qLogKind)),
            qLogSummary,
            qLogDetail,
            qLogSpan,
            qLogDetail.Length > 0,
            false,
            QLogChipBuild(false, qLogPhrase));

    private static bool QLogLineRead(
        ReadOnlySpan<char> qLogSpan, ref int qLogOffset, out ReadOnlySpan<char> qLogLine)
    {
        if (qLogOffset > qLogSpan.Length)
        {
            qLogLine = default;
            return false;
        }

        qLogSpan = qLogSpan.Slice(qLogOffset);
        int qLogIndex = qLogSpan.IndexOf('\n');
        if (qLogIndex < 0)
        {
            qLogLine = qLogSpan;
            qLogOffset += qLogSpan.Length + 1;
            return true;
        }

        qLogLine = qLogSpan.Slice(0, qLogIndex);
        if (qLogLine.EndsWith("\r", StringComparison.Ordinal))
        {
            qLogLine = qLogLine.Slice(0, qLogLine.Length - 1);
        }

        qLogOffset += qLogIndex + 1;
        return true;
    }

    private static (string Time, QLogKind Kind, string Summary, string Span) QLogLineParse(string qLogLine)
    {
        string[] qLogParts = qLogLine.Split("  ", 3, StringSplitOptions.None);
        string qLogTime = (qLogParts.ElementAtOrDefault(0) ?? string.Empty).Trim();
        QLogKind qLogKind = qLogParts.Length >= 2
            ? QLogKindParse((qLogParts.ElementAtOrDefault(1) ?? string.Empty).Trim())
            : QLogKind.QLogKindInfo;
        string qLogBody = qLogParts.Length >= 3 ? (qLogParts.ElementAtOrDefault(2) ?? string.Empty).Trim() : qLogLine;
        string qLogSpan = string.Empty;
        int qLogDash = qLogBody.LastIndexOf(" — ", StringComparison.Ordinal);
        if (qLogDash >= 0)
        {
            qLogSpan = qLogBody.Substring(qLogDash + 3).Trim();
            qLogBody = qLogBody.Substring(0, qLogDash).TrimEnd();
        }

        return (qLogTime, qLogKind, qLogBody, qLogSpan);
    }

    private static QLogRow QLogEntryCommit(
        int qLogNumber,
        (string Time, QLogKind Kind, string Summary, string Span) qLogDraft,
        StringBuilder qLogDetail,
        Func<string, string> qLogPhrase)
    {
        string qLogBody = qLogDetail.ToString();
        _ = qLogDetail.Clear();
        return QLogRowBuild(
            qLogNumber, qLogDraft.Time, qLogDraft.Kind, qLogDraft.Summary, qLogBody, qLogDraft.Span, qLogPhrase);
    }

    private static string QLogPhraseFind(QLogKind qLogKind)
    {
        foreach ((QLogKind qLogItemKind, string qLogPhraseKey) in QLogCategories)
        {
            if (qLogItemKind == qLogKind) { return qLogPhraseKey; }
        }

        return QLogDefaultCategory.Phrase;
    }

    private static QLogKind QLogKindParse(string qLogToken) =>
        qLogToken switch
        {
            "Loading" => QLogKind.QLogKindLoading,
            "Warning" => QLogKind.QLogKindCaution,
            "Error" => QLogKind.QLogKindFault,
            "Interaction" => QLogKind.QLogKindInteraction,
            "Work" => QLogKind.QLogKindWork,
            "UI" => QLogKind.QLogKindUi,
            "Media" or "FFmpeg" => QLogKind.QLogKindMedia,
            _ => QLogKind.QLogKindInfo,
        };

    private static string QLogTokenRead(QLogKind qLogKind) =>
        qLogKind switch
        {
            QLogKind.QLogKindLoading => "Loading",
            QLogKind.QLogKindCaution => "Warning",
            QLogKind.QLogKindFault => "Error",
            QLogKind.QLogKindInteraction => "Interaction",
            QLogKind.QLogKindWork => "Work",
            QLogKind.QLogKindUi => "UI",
            QLogKind.QLogKindMedia => "Media",
            _ => "Info",
        };

    private static string QLogSpanFormat(double qLogDuration) =>
        qLogDuration >= 1000.0
            ? string.Format(CultureInfo.InvariantCulture, "{0:0.00}s", qLogDuration / 1000.0)
            : string.Format(CultureInfo.InvariantCulture, "{0:0.0}ms", qLogDuration);
}
