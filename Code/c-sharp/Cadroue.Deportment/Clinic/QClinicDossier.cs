using System.Globalization;
using System.Text;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QClinicDossier
{
    internal static string QClinicResultFormat(
        LSalveReadReply lClinicReading,
        Func<string, string> lClinicWord,
        Func<LSalveKind, string?> lClinicStageName)
    {
        return lClinicReading.LSalveResultKind switch
        {
            LSalveResultKind.LSalveDefectResult => QClinicDefectFormat(lClinicReading, lClinicWord),
            LSalveResultKind.LSalveScanningResult => lClinicWord("Clinic.Result.Scanning"),
            LSalveResultKind.LSalveCleanResult => lClinicReading.LSalveDefects.Length > 0
                ? string.Format(
                    CultureInfo.CurrentCulture,
                    lClinicWord("Clinic.Result.OtherDefects"),
                    QClinicSummaryFormat(lClinicReading.LSalveDefects, lClinicStageName))
                : lClinicWord("Clinic.Result.Clean"),
            LSalveResultKind.LSalveFailureResult => string.IsNullOrEmpty(lClinicReading.LSalveDetail)
                ? lClinicWord("Clinic.Result.Failed")
                : lClinicReading.LSalveDetail,
            LSalveResultKind.LSalveUncheckedResult when
                lClinicReading.LSalveReplyKind == LSalveReplyKind.LSalveSalvageKind =>
                lClinicReading.LSalveScanning
                    ? lClinicWord("Clinic.Result.Scanning")
                    : lClinicReading.LSalveDefects.Length > 0
                        ? string.Format(
                            CultureInfo.CurrentCulture,
                            lClinicWord("Clinic.Result.VerdictSummary"),
                            QClinicSummaryFormat(lClinicReading.LSalveDefects, lClinicStageName))
                        : string.Empty,
            _ => lClinicWord("Clinic.Result.Empty"),
        };
    }

    private static string QClinicDefectFormat(LSalveReadReply lClinicReading, Func<string, string> lClinicWord)
    {
        string? lClinicDefect = QClinicDefectRead(lClinicReading.LSalveDefectKind);
        string? lClinicRepair = QClinicRepairRead(lClinicReading.LSalveDefectKind, lClinicReading.LSalveDefectPrefix);
        if (lClinicDefect is null || lClinicRepair is null)
        {
            return lClinicWord("Clinic.Result.Unread");
        }

        var lClinicBuilder = new StringBuilder();
        QClinicLineAppend(lClinicBuilder, lClinicWord("Clinic.Result.Defect"), lClinicWord(lClinicDefect));
        QClinicLineAppend(lClinicBuilder, lClinicWord("Clinic.Result.Evidence"), lClinicReading.LSalveDetail);
        QClinicLineAppend(lClinicBuilder, lClinicWord("Clinic.Result.Repair"), lClinicWord(lClinicRepair));
        return lClinicBuilder.ToString();
    }

    private static string QClinicSummaryFormat(
        LSalveKind[] lClinicDefects, Func<LSalveKind, string?> lClinicStageName) =>
        string.Join(
            ", ",
            lClinicDefects.Select(lClinicStageName).Where(lClinicLabel => !string.IsNullOrEmpty(lClinicLabel)));

    private static void QClinicLineAppend(StringBuilder lClinicBuilder, string lClinicLabel, string lClinicValue)
    {
        if (string.IsNullOrWhiteSpace(lClinicValue)) { return; }
        if (lClinicBuilder.Length > 0) { lClinicBuilder.Append('\n'); }
        if (!string.IsNullOrWhiteSpace(lClinicLabel))
        {
            lClinicBuilder.Append(lClinicLabel).Append(": ");
        }
        lClinicBuilder.Append(lClinicValue);
    }

    private static string? QClinicDefectRead(LSalveKind lClinicKind) => lClinicKind switch
    {
        LSalveKind.LSalveKindContainer => "Clinic.Defect.Container",
        LSalveKind.LSalveKindTruncation => "Clinic.Defect.Truncation",
        LSalveKind.LSalveKindTransport => "Clinic.Defect.Transport",
        LSalveKind.LSalveKindMetadata => "Clinic.Defect.Metadata",
        LSalveKind.LSalveKindIndex => "Clinic.Defect.Index",
        LSalveKind.LSalveKindFraming => "Clinic.Defect.Framing",
        LSalveKind.LSalveKindConfiguration => "Clinic.Defect.Configuration",
        LSalveKind.LSalveKindTiming => "Clinic.Defect.Timing",
        LSalveKind.LSalveSecondaryKind => "Clinic.Defect.Secondary",
        LSalveKind.LSalveSliceKind => "Clinic.Defect.Ffvone",
        LSalveKind.LSalveCodedKind => "Clinic.Defect.Coded",
        _ => null,
    };

    private static string? QClinicRepairRead(LSalveKind lClinicKind, bool lClinicPrefix) => lClinicKind switch
    {
        LSalveKind.LSalveKindContainer => "Clinic.Repair.Container",
        LSalveKind.LSalveKindTruncation => lClinicPrefix
            ? "Clinic.Repair.TruncationPrefix"
            : "Clinic.Repair.Truncation",
        LSalveKind.LSalveKindTransport => "Clinic.Repair.Transport",
        LSalveKind.LSalveKindMetadata => "Clinic.Repair.Metadata",
        LSalveKind.LSalveKindIndex => "Clinic.Repair.Index",
        LSalveKind.LSalveKindFraming => "Clinic.Repair.Framing",
        LSalveKind.LSalveKindConfiguration => "Clinic.Repair.Configuration",
        LSalveKind.LSalveKindTiming => "Clinic.Repair.Timing",
        LSalveKind.LSalveSecondaryKind => "Clinic.Repair.Secondary",
        LSalveKind.LSalveSliceKind => "Clinic.Repair.Ffvone",
        LSalveKind.LSalveCodedKind => "Clinic.Repair.Coded",
        _ => null,
    };
}
