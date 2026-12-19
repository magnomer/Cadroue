using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed record QBinnacleReading(
    bool QBinnacleNavigation, bool QBinnacleRunning, bool QBinnacleRestPresence,
    bool QBinnacleStartAccess, bool QBinnacleCancelAccess, bool QBinnacleStopAccess,
    bool QBinnacleRemoveAccess, bool QBinnacleClearAccess, bool QBinnacleEmptyAccess,
    bool QBinnacleAutoAccess, bool QBinnacleAutoState, double QBinnacleProgress,
    string QBinnacleHead, string QBinnacleAccent, string QBinnacleTail, string QBinnacleStation);

internal static class QBinnacleStatus
{
    internal static QBinnacleReading QBinnacleStatusRead(
        LForemanOverview? lBinnacleReply, double lBinnacleFraction, int lBinnacleOrdinalCount,
        Func<string, string> lBinnacleGlossary, QIgnitionFaultReader lBinnacleFault)
    {
        var lBinnacleStatus = lBinnacleReply is { LForemanPresence: true } ? lBinnacleReply : null;
        bool lBinnacleNavigation = (lBinnacleStatus?.LForemanStations ?? 0) > 1;
        bool lBinnacleRunning = lBinnacleStatus is
        { LForemanRunning: true, LForemanRespite: false, LForemanSuspension: false };
        (string lBinnacleHead, string? lBinnacleAccent, string? lBinnacleTail) =
            QBinnacleStatusFormat(lBinnacleReply, lBinnacleFraction, lBinnacleGlossary, lBinnacleFault);
        string lBinnacleName = lBinnacleStatus switch
        {
            null => string.Empty,
            { LForemanTabPresence: false } => lBinnacleGlossary("Console.Station.Background"),
            { LForemanNamePresence: true } => lBinnacleStatus.LForemanName,
            { LForemanOrdinalPresence: false } => lBinnacleGlossary("Tab.Worklist"),
            _ => string.Format(lBinnacleGlossary("Console.Station.Numbered"), lBinnacleGlossary("Tab.Worklist"),
                lBinnacleStatus.LForemanOrdinal, lBinnacleOrdinalCount),
        };
        return new(
            lBinnacleNavigation,
            lBinnacleRunning,
            !lBinnacleRunning && lBinnacleStatus is not null,
            lBinnacleStatus is { LForemanTotal: > 0 } && !lBinnacleRunning,
            lBinnacleStatus?.LForemanSnapshots.Length > 0,
            lBinnacleStatus is { LForemanRunning: true } or { LForemanSuspension: true } or { LForemanRespite: true },
            lBinnacleStatus?.LForemanRemoval == true,
            lBinnacleStatus?.LForemanCompletion > 0,
            lBinnacleStatus?.LForemanTotal > 0,
            lBinnacleStatus is not null,
            lBinnacleStatus?.LForemanAutomation == true,
            lBinnacleFraction,
            lBinnacleHead,
            lBinnacleAccent ?? string.Empty,
            lBinnacleTail ?? string.Empty,
            lBinnacleName);
    }

    internal static (string, string?, string?) QBinnacleStatusFormat(
        LForemanOverview? lBinnacleReply, double lBinnacleFraction,
        Func<string, string> lBinnacleGlossary, QIgnitionFaultReader lBinnacleFaultReader)
    {
        if (lBinnacleReply is not { LForemanPresence: true } lBinnacleStatus)
        { return (string.Empty, null, null); }
        if (lBinnacleStatus.LForemanFault is { LForemanPresence: true } lBinnacleFault)
        {
            return (QBinnacleFaultFormat(lBinnacleFault, lBinnacleGlossary, lBinnacleFaultReader), null, null);
        }
        string? lBinnacleTail = lBinnacleStatus.LForemanCaution switch
        {
            LForemanCaution.LForemanCautionRespite => lBinnacleGlossary("Console.Caution.Respite"),
            _ => null,
        };
        if (!lBinnacleStatus.LForemanAvailability)
        { return (lBinnacleGlossary("Console.Fault.Board"), null, lBinnacleTail); }
        if (lBinnacleStatus.LForemanTotal == 0)
        { return (lBinnacleGlossary("Console.Status.Empty"), null, lBinnacleTail); }
        string lBinnacleCompletion = string.Format(lBinnacleGlossary("Console.Done.Format"),
            lBinnacleStatus.LForemanCompletion, lBinnacleStatus.LForemanTotal);
        string? lBinnacleAccent = lBinnacleStatus.LForemanSuspension
            ? lBinnacleGlossary("Console.State.Suspended")
            : lBinnacleStatus.LForemanRespite
                ? lBinnacleGlossary.Invoke("Console.State.Paused") : null;
        int lBinnacleCount = lBinnacleStatus.LForemanSnapshots.Length;
        if (lBinnacleCount == 0)
        {
            string lBinnacleState = lBinnacleAccent ?? lBinnacleGlossary.Invoke(
                lBinnacleStatus.LForemanRunning ? "Console.State.Running" : "Tab.Worklist");
            return (string.Format(lBinnacleGlossary("Console.Status.Pending"),
                lBinnacleState, lBinnacleCompletion, lBinnacleStatus.LForemanBacklog), null, lBinnacleTail);
        }

        string lBinnacleHead = lBinnacleStatus.LForemanSnapshots is [var lBinnacleSnapshot]
            ? string.Format(lBinnacleGlossary("Console.Status.Running"),
                lBinnacleSnapshot.LForemanOutput, lBinnacleCompletion,
                lBinnacleSnapshot.LForemanStage == LForemanStage.LForemanStageAbsence
                && !string.IsNullOrEmpty(lBinnacleSnapshot.LForemanMessage)
                    ? lBinnacleSnapshot.LForemanMessage
                    : QBinnacleStageFormat(lBinnacleSnapshot.LForemanStage, lBinnacleGlossary),
                lBinnacleFraction)
            : string.Format(lBinnacleGlossary("Console.Status.MultipleRunning"),
                lBinnacleCount, lBinnacleFraction, lBinnacleCompletion);
        return (lBinnacleHead, lBinnacleAccent, lBinnacleTail);
    }

    internal static string QBinnacleAnswerFormat(
        LForemanGateAnswer lBinnacleAnswer, Func<string, string> lBinnacleGlossary) =>
        lBinnacleAnswer.LForemanVerdict switch
        {
            LForemanVerdict.LForemanAdvisory =>
                QBinnacleRemoval.QBinnacleRemovalFormat(lBinnacleAnswer, lBinnacleGlossary),
            LForemanVerdict.LForemanFailureHost => string.Format(
                lBinnacleGlossary("Console.Fault.Host"),
                lBinnacleAnswer.LForemanDetailPresence
                    ? lBinnacleAnswer.LForemanDetail : lBinnacleGlossary("Console.Fault.Board")),
            LForemanVerdict.LForemanFailureStation => lBinnacleGlossary("Console.Fault.Station"),
            LForemanVerdict.LForemanRefusalName => string.Format(
                lBinnacleGlossary("Console.Fault.Refused"),
                QBinnacleRefusalFormat(LForemanRefusalKind.LForemanRefusalName, lBinnacleGlossary)),
            LForemanVerdict.LForemanRefusalEncoding => string.Format(
                lBinnacleGlossary("Console.Fault.Refused"),
                QBinnacleRefusalFormat(LForemanRefusalKind.LForemanRefusalEncoding, lBinnacleGlossary)),
            LForemanVerdict.LForemanRefusalSheet => string.Format(
                lBinnacleGlossary("Console.Fault.Refused"),
                QBinnacleRefusalFormat(LForemanRefusalKind.LForemanRefusalSheet, lBinnacleGlossary)),
            LForemanVerdict.LForemanRefusalConflict => string.Format(
                lBinnacleGlossary("Console.Fault.Refused"),
                QBinnacleRefusalFormat(LForemanRefusalKind.LForemanRefusalConflict, lBinnacleGlossary)),
            LForemanVerdict.LForemanRefusalContention => string.Format(
                lBinnacleGlossary("Console.Fault.Refused"),
                QBinnacleRefusalFormat(LForemanRefusalKind.LForemanRefusalContention, lBinnacleGlossary)),
            LForemanVerdict.LForemanRefusalOccupancy => string.Format(
                lBinnacleGlossary("Console.Fault.Refused"),
                QBinnacleRefusalFormat(LForemanRefusalKind.LForemanRefusalOccupancy, lBinnacleGlossary)),
            _ => lBinnacleAnswer.LForemanDetailPresence
                ? lBinnacleAnswer.LForemanDetail : lBinnacleGlossary("Console.Fault.Unknown"),
        };

    private static string QBinnacleFaultFormat(
        LForemanFault lBinnacleFault, Func<string, string> lBinnacleGlossary,
        QIgnitionFaultReader lBinnacleFaultReader) =>
        lBinnacleFault.LForemanExit is { } lBinnacleExit
            ? lBinnacleFaultReader(
                QIgnitionFaultMode.QIgnitionFaultSummary,
                lBinnacleExit.LForemanExitCode,
                lBinnacleExit.LForemanExitKey,
                lBinnacleExit.LForemanExitSymbol,
                lBinnacleExit.LForemanExitVisibility,
                lBinnacleFault.LForemanCauseRefusal.LForemanDetail)
            : lBinnacleFault.LForemanCauseKind switch
            {
                LForemanCauseKind.LForemanPreviewCause => string.Format(
                    lBinnacleGlossary("Console.Fault.Preview"),
                    lBinnacleFault.LForemanCauseRefusal.LForemanDetailPresence
                        ? lBinnacleFault.LForemanCauseRefusal.LForemanDetail
                        : QBinnacleRefusalFormat(lBinnacleFault.LForemanCauseRefusal.LForemanKind, lBinnacleGlossary)),
                LForemanCauseKind.LForemanSettlementCause => lBinnacleGlossary("Console.Fault.Settlement"),
                LForemanCauseKind.LForemanExecutionCause or LForemanCauseKind.LForemanCleanupCause =>
                    lBinnacleFault.LForemanCauseRefusal.LForemanDetailPresence
                        ? lBinnacleFault.LForemanCauseRefusal.LForemanDetail
                        : lBinnacleGlossary("Console.Fault.Board"),
                _ => lBinnacleFault.LForemanCauseRefusal.LForemanDetailPresence
                    ? lBinnacleFault.LForemanCauseRefusal.LForemanDetail
                    : lBinnacleGlossary("Console.Fault.Board"),
            };

    private static string QBinnacleRefusalFormat(
        LForemanRefusalKind lBinnacleKind, Func<string, string> lBinnacleGlossary) =>
        lBinnacleGlossary(lBinnacleKind switch
        {
            LForemanRefusalKind.LForemanRefusalName => "Console.Fault.Name",
            LForemanRefusalKind.LForemanRefusalEncoding => "Console.Fault.Encoding",
            LForemanRefusalKind.LForemanRefusalSheet => "Console.Fault.Sheet",
            LForemanRefusalKind.LForemanRefusalConflict => "Console.Fault.Conflict",
            LForemanRefusalKind.LForemanRefusalContention => "Console.Fault.Contention",
            LForemanRefusalKind.LForemanRefusalOccupancy => "Console.Fault.Occupancy",
            _ => "Console.Fault.Board",
        });

    private static string QBinnacleStageFormat(
        LForemanStage lBinnacleStage, Func<string, string> lBinnacleGlossary) =>
        lBinnacleGlossary(lBinnacleStage switch
        {
            LForemanStage.LForemanStageExtract => "Console.Stage.Extract",
            LForemanStage.LForemanStageAnalysis => "Console.Stage.Analyze",
            LForemanStage.LForemanStageTreatment => "Console.Stage.Process",
            LForemanStage.LForemanStageMultiplex => "Console.Stage.Mux",
            LForemanStage.LForemanStageDuplicate => "Console.Stage.Copy",
            _ => "Console.Stage.Encode",
        });
}
