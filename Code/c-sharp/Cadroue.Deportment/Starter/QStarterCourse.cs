using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QStarterCourse
{
    internal static string QStarterTipRead(
        bool qStarterChannelState, LQuireTitle qStarterTab, Func<string, string> qStarterGlossary) =>
        qStarterGlossary(qStarterChannelState ? "Action.FunnelAll.Tooltip"
            : qStarterTab.LQuireIdentity == Guid.Empty ? "Action.AddAll.Tooltip" : qStarterTab.LQuireKind switch
            {
                LQuireKind.LQuireKindDivision => "Action.AddAll.SplitTooltip",
                LQuireKind.LQuireKindAudio => "Action.AudioAll.Tooltip",
                LQuireKind.LQuireKindEdit or LQuireKind.LQuireKindFix => "Action.EditAll.Tooltip",
                _ => "Action.AddAll.Tooltip",
            });

    internal static QStarterKind QStarterKindRead(LQuireKind qStarterKind) => qStarterKind switch
    {
        LQuireKind.LQuireKindDivision => QStarterKind.QStarterKindDivision,
        LQuireKind.LQuireKindEdit => QStarterKind.QStarterKindEdit,
        LQuireKind.LQuireKindFix => QStarterKind.QStarterKindFix,
        LQuireKind.LQuireKindAudio => QStarterKind.QStarterKindAudio,
        LQuireKind.LQuireKindConversion => QStarterKind.QStarterKindConversion,
        LQuireKind.LQuireKindMerger => QStarterKind.QStarterKindMerger,
        LQuireKind.LQuireKindChannel => QStarterKind.QStarterKindChannel,
        _ => QStarterKind.QStarterKindBatch,
    };

    internal static string QStarterReplyRead(LSortieVerdict qStarterVerdict, Func<string, string> qStarterGlossary) =>
        qStarterVerdict == LSortieVerdict.LSortieAcceptance ? string.Empty : qStarterGlossary(qStarterVerdict switch
        {
            LSortieVerdict.LSortieReasonCycle => "Action.Reason.Cycle",
            LSortieVerdict.LSortieReasonIdentifier => "Action.Reason.TabAbsence",
            _ => "Action.Reason.Fallback",
        });

    internal static string QStarterResultRead(
        LSortieResult qStarterResult, nuint qStarterCount, Func<string, string> qStarterGlossary,
        LSortieGesture qStarterGesture = LSortieGesture.LSortieQueuedGesture) =>
        qStarterResult == LSortieResult.LSortieAcceptance
            ? string.Format(qStarterGlossary(qStarterCount switch
            {
                0 => "Action.Queued.Zero",
                1 => "Action.Queued.One",
                _ => "Action.Queued.Many",
            }), qStarterCount) + (qStarterGesture == LSortieGesture.LSortieUrgentGesture && qStarterCount > 0
                ? " " + qStarterGlossary("Terms.Priority") + " · " + qStarterGlossary("Roster.Priority.High") : "")
            : qStarterGlossary(qStarterResult switch
            {
                LSortieResult.LSortieRefusalIdentifier => "Action.Cause.Identifier",
                LSortieResult.LSortieRefusalSource => "Action.Cause.Source",
                LSortieResult.LSortieRefusalVacancy => "Action.Cause.Vacancy",
                LSortieResult.LSortieRefusalAbsence => "Action.Cause.Absence",
                LSortieResult.LSortieRefusalIncompatibility => "Action.Cause.Incompatibility",
                LSortieResult.LSortieRefusalDestination => "Action.Cause.Destination",
                LSortieResult.LSortieRefusalEmptiness => "Action.Cause.Emptiness",
                LSortieResult.LSortieRefusalRestriction => "Action.Cause.Restriction",
                LSortieResult.LSortieStartOverlap => "Action.Cause.Overlap",
                LSortieResult.LSortieStartSpawn => "Action.Cause.Spawn",
                LSortieResult.LSortieStartExhaustion => "Action.Cause.Exhaustion",
                _ => "Action.Cause.Unavailability",
            });

    internal static string QStarterCountFormat(LSortieReceipt qStarterReceipt, Func<string, string> qStarterGlossary)
    {
        string qStarterCount = QStarterResultRead(
            LSortieResult.LSortieAcceptance, qStarterReceipt.LSortieJobs, qStarterGlossary,
            qStarterReceipt.LSortieGesture);
        string qStarterStatus = qStarterReceipt.LSortieEnding switch
        {
            LSortieEnding.LSortieEndingFailure => qStarterGlossary("Action.All.Failed"),
            LSortieEnding.LSortieEndingHalt => qStarterGlossary("Action.All.Stopped"),
            _ => string.Empty,
        };
        string qStarterDetail = string.Format(qStarterGlossary("Action.All.SourceCounts"),
            qStarterReceipt.LSortieOmission, qStarterReceipt.LSortieRefusal, qStarterReceipt.LSortieUncertainty);
        string qStarterIssue = string.Empty;
        if (qStarterReceipt.LSortieReason != LSortieResult.LSortieAcceptance)
        {
            string qStarterCause = QStarterResultRead(qStarterReceipt.LSortieReason, 0, qStarterGlossary);
            qStarterIssue = qStarterReceipt.LSortiePathPresence
                ? string.Format(qStarterGlossary("Action.All.FirstIssuePath"), qStarterCause,
                    qStarterReceipt.LSortiePath)
                : string.Format(qStarterGlossary("Action.All.FirstIssue"), qStarterCause);
        }

        string qStarterLabel = qStarterGlossary(qStarterReceipt.LSortieGesture switch
        {
            LSortieGesture.LSortieQueuedGesture => "Action.AddList",
            LSortieGesture.LSortieUrgentGesture => "Action.Execute",
            _ => "Action.AddAll",
        });
        return qStarterLabel + " · " + string.Join(" ",
            new[] { qStarterStatus, qStarterCount, qStarterDetail, qStarterIssue }
            .Where(qStarterValue => qStarterValue.Length > 0));
    }

    internal static string QStarterRowFormat(LSortieRow qStarterRow, Func<string, string> qStarterGlossary)
    {
        string qStarterStatus = qStarterGlossary(qStarterRow.LSortieStatus switch
        {
            LSortieRowStatus.LSortieRowAcceptance => "Action.Outcome.Accepted",
            LSortieRowStatus.LSortieRowSkip => "Action.Outcome.Skipped",
            LSortieRowStatus.LSortieRowRefusal => "Action.Outcome.Refused",
            _ => "Action.Outcome.Uncertain",
        });
        string qStarterReason = qStarterRow.LSortieStatus switch
        {
            LSortieRowStatus.LSortieRowSkip => qStarterGlossary(qStarterRow.LSortieSkip switch
            {
                LSortieSkip.LSortieSkipSeal => "Action.Cause.Seal",
                LSortieSkip.LSortieSkipAbsence => "Action.Cause.Absence",
                _ => "Action.Cause.Sibling",
            }),
            LSortieRowStatus.LSortieRowRefusal => QStarterResultRead(qStarterRow.LSortieReason, 0, qStarterGlossary),
            LSortieRowStatus.LSortieRowUncertainty => qStarterGlossary("Action.Cause.Unconfirmed"),
            _ => string.Empty,
        };
        if (qStarterRow.LSortieGroup.Length > 0)
        {
            string qStarterGroup = qStarterRow.LSortieGroup;
            if (qStarterRow.LSortieStatus == LSortieRowStatus.LSortieRowAcceptance)
            {
                qStarterStatus = qStarterGlossary(qStarterRow.LSortieJobs > 0
                    ? "Action.Group.Queued" : "Action.Group.Included");
            }
            return string.Format(qStarterGlossary("Action.Group.Detail"), qStarterRow.LSortieOrdinal + 1,
                qStarterGroup, qStarterStatus, qStarterRow.LSortiePath)
                + (qStarterReason.Length == 0 ? string.Empty : " · " + qStarterReason);
        }
        return qStarterReason.Length == 0
            ? string.Format(qStarterGlossary("Action.All.DetailRow"), qStarterRow.LSortieOrdinal + 1,
                qStarterStatus, qStarterRow.LSortieJobs, qStarterRow.LSortiePath)
            : string.Format(qStarterGlossary("Action.All.DetailRowReason"), qStarterRow.LSortieOrdinal + 1,
                qStarterStatus, qStarterRow.LSortieJobs, qStarterReason, qStarterRow.LSortiePath);
    }

    internal static string QStarterChannelFormat(
        LWeirRunSummary qStarterSummary, Func<string, string> qStarterGlossary)
    {
        if (qStarterSummary.LWeirVerdict != LWeirVerdict.LWeirAcceptance)
        { return QStarterChannelRead(qStarterSummary.LWeirVerdict, qStarterGlossary); }

        List<string> qStarterParts =
        [
            string.Format(qStarterGlossary("Action.Funnel.Routed"),
                qStarterSummary.LWeirCount, qStarterSummary.LWeirTotal),
        ];
        if (qStarterSummary.LWeirRemainder > 0)
        {
            qStarterParts.Add(
                string.Format(qStarterGlossary("Action.Funnel.Unmatched"), qStarterSummary.LWeirRemainder));
        }
        if (qStarterSummary.LWeirFault > 0)
        {
            qStarterParts.Add(
                string.Format(qStarterGlossary("Action.Funnel.InvalidRegex"), qStarterSummary.LWeirFault));
        }
        if (qStarterSummary.LWeirCycle > 0)
        {
            qStarterParts.Add(
                string.Format(qStarterGlossary("Action.Funnel.CycleRefused"), qStarterSummary.LWeirCycle));
        }
        return string.Join(" ", qStarterParts);
    }

    internal static string QStarterChannelRead(
        LWeirVerdict qStarterVerdict, Func<string, string> qStarterGlossary) =>
        qStarterVerdict == LWeirVerdict.LWeirAcceptance ? string.Empty : qStarterGlossary(qStarterVerdict switch
        {
            LWeirVerdict.LWeirReasonUnsuitability => "Funnel.Refusal.Unsuitability",
            LWeirVerdict.LWeirUnknownReason => "Funnel.Refusal.Unknown",
            LWeirVerdict.LWeirReasonMismatch => "Funnel.Refusal.Mismatch",
            LWeirVerdict.LWeirReasonJoin => "Funnel.Refusal.Join",
            LWeirVerdict.LWeirReasonDuplicate => "Funnel.Refusal.Duplicate",
            LWeirVerdict.LWeirReasonBoundary => "Funnel.Refusal.Boundary",
            LWeirVerdict.LWeirUnreachableReason => "Funnel.Refusal.Unreachable",
            _ => "Funnel.Refusal.Unavailability",
        });

    internal static string QStarterNoticeBuild(
        string qStarterRefusal, string qStarterSetting, string qStarterAction, string qStarterReceipt) =>
        string.Join("\n", new[] { qStarterRefusal, qStarterSetting, qStarterAction, qStarterReceipt }
            .Where(qStarterMessage => qStarterMessage.Length > 0)
            .Distinct());
}
