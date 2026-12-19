using System.Collections.ObjectModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QRosterWork
{
    internal static void QRosterCardsSync(
        ObservableCollection<QRosterCard> qRosterCardList,
        LHeadcountSheet[] qRosterSheetList,
        Dictionary<Guid, bool> qRosterExpansion,
        bool qRosterCompletedCollapse,
        Func<string, string> qRosterPhrase)
    {
        string qRosterChosen = qRosterPhrase("Tab.Chosen");
        string qRosterCollapse = qRosterPhrase("Roster.Card.Collapse");
        string qRosterExpansionLabel = qRosterPhrase("Roster.Card.Expand");

        int qRosterIndex = 0;
        foreach (LHeadcountSheet qRosterSheet in qRosterSheetList)
        {
            Guid qRosterBatch = qRosterSheet.LHeadcountBatch;
            QRosterCard qRosterCard = QRosterItemFind(qRosterCardList, qRosterIndex, qRosterBatch,
                static qRosterItem => qRosterItem.QRosterBatch,
                static qRosterKey => new QRosterCard { QRosterBatch = qRosterKey });

            bool qRosterExpansionState = qRosterExpansion.GetValueOrDefault(
                qRosterBatch, !qRosterSheet.LHeadcountCompletion || !qRosterCompletedCollapse);
            string qRosterTitle = QRosterTitleFormat(qRosterSheet, qRosterPhrase);

            qRosterCard.QRosterCardTitle = qRosterTitle;
            qRosterCard.QRosterCardSelection = qRosterSheet.LHeadcountSelection;
            qRosterCard.QRosterCardCaption = qRosterSheet.LHeadcountSelection
                ? $"{qRosterChosen} {qRosterTitle}" : qRosterTitle;
            qRosterCard.QRosterCardExpansion = qRosterExpansionState;
            qRosterCard.QRosterExpansionCaption = qRosterExpansionState ? qRosterCollapse : qRosterExpansionLabel;

            if (qRosterExpansionState)
            {
                QRosterFilesSync(qRosterCard.QRosterFileList, qRosterSheet.LHeadcountGroupList,
                    qRosterSheet.LHeadcountSelection, qRosterChosen, qRosterPhrase);
            }
            else if (qRosterCard.QRosterFileList.Count > 0)
            {
                qRosterCard.QRosterFileList.Clear();
            }

            qRosterIndex++;
        }

        while (qRosterCardList.Count > qRosterSheetList.Length)
        { qRosterCardList.RemoveAt(qRosterCardList.Count - 1); }
    }

    internal static Guid[] QRosterOrderBuild(ObservableCollection<QRosterCard> qRosterCardList)
    {
        List<Guid> qRosterOrder = [];
        foreach (QRosterCard qRosterCard in qRosterCardList)
        {
            if (!qRosterCard.QRosterCardExpansion) { continue; }
            foreach (QRosterFile qRosterFile in qRosterCard.QRosterFileList)
            {
                foreach (QRosterRow qRosterRow in qRosterFile.QRosterRowList)
                { qRosterOrder.Add(qRosterRow.QRosterIdentity); }
            }
        }

        return [.. qRosterOrder];
    }

    internal static string QRosterOfferFormat(
        Func<string, string> qRosterPhrase, LHeadcountOffer qRosterOffer, nuint qRosterCount) =>
        qRosterOffer switch
        {
            LHeadcountOffer.LHeadcountOfferRenewal => qRosterCount == 1
                ? qRosterPhrase("Roster.Menu.Restart")
                : string.Format(qRosterPhrase("Roster.Menu.RestartMany"), qRosterCount),
            LHeadcountOffer.LHeadcountOfferCancellation => qRosterCount == 1
                ? qRosterPhrase("Roster.Menu.Cancel")
                : string.Format(qRosterPhrase("Roster.Menu.CancelMany"), qRosterCount),
            LHeadcountOffer.LHeadcountOfferRelay when qRosterCount > 0 => qRosterCount == 1
                ? qRosterPhrase("Roster.Relay.One")
                : string.Format(qRosterPhrase("Roster.Relay.Many"), qRosterCount),
            _ => string.Empty,
        };

    internal static List<QRosterRelay> QRosterRelayBuild(
        LQuireTitle[] qRosterTitleList, Guid qRosterCurrentTab, Func<LQuireTitle, string> qRosterCaption)
    {
        List<QRosterRelay> qRosterList = [];
        foreach (LQuireTitle qRosterTitle in qRosterTitleList)
        {
            if (qRosterTitle.LQuireIdentity == qRosterCurrentTab
                || qRosterTitle.LQuireKind == LQuireKind.LQuireKindBatch)
            { continue; }
            qRosterList.Add(new QRosterRelay(qRosterTitle.LQuireIdentity, qRosterCaption(qRosterTitle)));
        }

        return qRosterList;
    }

    private static Item QRosterItemFind<Item>(
        ObservableCollection<Item> qRosterList, int qRosterIndex, Guid qRosterIdentity,
        Func<Item, Guid> qRosterSelector, Func<Guid, Item> qRosterFactory) where Item : class
    {
        if (qRosterList.ElementAtOrDefault(qRosterIndex) is { } qRosterCurrent
            && qRosterSelector(qRosterCurrent) == qRosterIdentity)
        { return qRosterCurrent; }

        int qRosterSearch = qRosterIndex + 1;
        foreach (Item qRosterItem in qRosterList.Skip(qRosterSearch))
        {
            if (qRosterSelector(qRosterItem) == qRosterIdentity)
            {
                qRosterList.Move(qRosterSearch, qRosterIndex);
                return qRosterItem;
            }
            qRosterSearch++;
        }

        Item qRosterEntry = qRosterFactory(qRosterIdentity);
        qRosterList.Insert(qRosterIndex, qRosterEntry);
        return qRosterEntry;
    }

    private static void QRosterFilesSync(
        ObservableCollection<QRosterFile> qRosterFileList,
        LHeadcountFolio[] qRosterGroupList,
        bool qRosterSelection,
        string qRosterChosen,
        Func<string, string> qRosterPhrase)
    {
        int qRosterIndex = 0;
        foreach (LHeadcountFolio qRosterGroup in qRosterGroupList)
        {
            QRosterFile qRosterFile;
            if (qRosterFileList.ElementAtOrDefault(qRosterIndex) is { } qRosterCurrent)
            { qRosterFile = qRosterCurrent; }
            else
            {
                qRosterFile = new QRosterFile();
                qRosterFileList.Add(qRosterFile);
            }

            qRosterFile.QRosterFileTitle = QRosterFileFormat(qRosterGroup, qRosterPhrase);
            qRosterFile.QRosterFileState = !qRosterSelection
                && qRosterGroup.LHeadcountLineList.LastOrDefault().LHeadcountStage;
            QRosterRowsSync(qRosterFile.QRosterRowList, qRosterGroup.LHeadcountLineList, qRosterChosen, qRosterPhrase);
            qRosterIndex++;
        }

        while (qRosterFileList.Count > qRosterGroupList.Length)
        { qRosterFileList.RemoveAt(qRosterFileList.Count - 1); }
    }

    private static void QRosterRowsSync(
        ObservableCollection<QRosterRow> qRosterRowList,
        LHeadcountLine[] qRosterLineList,
        string qRosterChosen,
        Func<string, string> qRosterPhrase)
    {
        int qRosterIndex = 0;
        foreach (LHeadcountLine qRosterLine in qRosterLineList)
        {
            QRosterRow qRosterRow = QRosterItemFind(qRosterRowList, qRosterIndex, qRosterLine.LHeadcountIdentity,
                static qRosterItem => qRosterItem.QRosterIdentity,
                static qRosterKey => new QRosterRow { QRosterIdentity = qRosterKey });
            QRosterRowUpdate(qRosterRow, qRosterLine, qRosterChosen, qRosterPhrase);
            qRosterRow.QRosterStageEnd = qRosterIndex == qRosterLineList.Length - 1;
            qRosterIndex++;
        }

        while (qRosterRowList.Count > qRosterLineList.Length)
        { qRosterRowList.RemoveAt(qRosterRowList.Count - 1); }
    }

    private static void QRosterRowUpdate(
        QRosterRow qRosterRow, LHeadcountLine qRosterLine, string qRosterChosen, Func<string, string> qRosterPhrase)
    {
        string qRosterLabel = QRosterStageFormat(qRosterLine, qRosterPhrase);
        string qRosterPriority = QRosterPriorityFormat(qRosterLine.LHeadcountUrgency, qRosterPhrase);
        string qRosterLength = qRosterLine.LHeadcountMeasurement
            ? qRosterPhrase("Roster.Value.Measuring")
            : qRosterLine.LHeadcountLength.LHourglassSpan == TimeSpan.Zero
                ? qRosterPhrase("Roster.Value.Unknown")
                : qRosterLine.LHeadcountLength.LHourglassSpan.ToString("g");
        string qRosterMeter = qRosterLine.LHeadcountFraction.ToString("P0");
        string qRosterRatio = qRosterLine.LHeadcountRatioPresence
            ? qRosterLine.LHeadcountRatio.ToString("P0") : string.Empty;
        string qRosterState = qRosterPhrase(qRosterLine.LHeadcountCondition switch
        {
            LHeadcountCondition.LHeadcountPendingCondition => "Roster.State.Pending",
            LHeadcountCondition.LHeadcountConditionRunning => "Roster.State.Running",
            LHeadcountCondition.LHeadcountConditionCompletion => "Roster.State.Done",
            LHeadcountCondition.LHeadcountConditionFailure => "Roster.State.Failed",
            LHeadcountCondition.LHeadcountUnresolvedCondition => "Roster.State.Unresolved",
            LHeadcountCondition.LHeadcountPartialCondition => "Roster.State.Partial",
            LHeadcountCondition.LHeadcountConditionBlockage => "Roster.State.Blocked",
            LHeadcountCondition.LHeadcountConditionCancellation => "Roster.State.Cancelled",
            _ => "Roster.Value.Unknown",
        });
        string qRosterOwner = QRosterOwnerFormat(qRosterLine.LHeadcountKeeper, qRosterPhrase);
        string qRosterCaption = string.Join(" ", qRosterLabel, qRosterPriority, qRosterLength,
            qRosterMeter, qRosterRatio, qRosterState, qRosterOwner);

        qRosterRow.QRosterStageLabel = qRosterLabel;
        qRosterRow.QRosterStageCaption = qRosterLine.LHeadcountSelection
            ? $"{qRosterChosen} {qRosterLabel}" : qRosterLabel;
        qRosterRow.QRosterStageState = qRosterLine.LHeadcountStage;
        qRosterRow.QRosterPriorityLabel = qRosterPriority;
        qRosterRow.QRosterLengthLabel = qRosterLength;
        qRosterRow.QRosterMeterLabel = qRosterMeter;
        qRosterRow.QRosterRatioLabel = qRosterRatio;
        qRosterRow.QRosterStateLabel = qRosterState;
        qRosterRow.QRosterOwnerLabel = qRosterOwner;
        qRosterRow.QRosterRowSelection = qRosterLine.LHeadcountSelection;
        qRosterRow.QRosterRowCaption = qRosterLine.LHeadcountSelection
            ? $"{qRosterChosen} {qRosterCaption}" : qRosterCaption;
    }

    internal static string QRosterPriorityFormat(bool qRosterUrgency, Func<string, string> qRosterPhrase) =>
        qRosterPhrase(qRosterUrgency ? "Roster.Priority.High" : "Roster.Priority.Normal");

    internal static string QRosterOwnerFormat(LHeadcountKeeper qRosterKeeper, Func<string, string> qRosterPhrase) =>
        qRosterKeeper switch
        {
            LHeadcountKeeper.LHeadcountKeeperStation => qRosterPhrase("Roster.Owner.ThisTab"),
            LHeadcountKeeper.LHeadcountKeeperSibling => qRosterPhrase("Roster.Owner.OtherTab"),
            LHeadcountKeeper.LHeadcountKeeperStranger => qRosterPhrase("Roster.Owner.OtherWindow"),
            _ => string.Empty,
        };

    private static string QRosterFileFormat(LHeadcountFolio qRosterGroup, Func<string, string> qRosterPhrase)
    {
        string qRosterName = qRosterGroup.LHeadcountNamePresence
            && !string.IsNullOrWhiteSpace(qRosterGroup.LHeadcountName)
            ? qRosterGroup.LHeadcountName
            : qRosterPhrase("Roster.Lineage.Unknown");
        int qRosterCount = qRosterGroup.LHeadcountLineList.Length;
        return qRosterCount == 1
            ? string.Format(qRosterPhrase("Roster.Lineage.One"), qRosterName)
            : string.Format(qRosterPhrase("Roster.Lineage.Many"), qRosterName, qRosterCount);
    }

    private static string QRosterStageFormat(LHeadcountLine qRosterLine, Func<string, string> qRosterPhrase)
    {
        if (qRosterLine.LHeadcountKind == LHeadcountKind.LHeadcountKindDivision && !qRosterLine.LHeadcountSubject)
        {
            string qRosterOutput = qRosterLine.LHeadcountNamePresence
                && !string.IsNullOrWhiteSpace(qRosterLine.LHeadcountName)
                ? qRosterLine.LHeadcountName
                : qRosterPhrase("Roster.Lineage.Unknown");
            return string.Format(qRosterPhrase("Roster.Lineage.Split"), qRosterOutput);
        }

        string qRosterTab = !string.IsNullOrWhiteSpace(qRosterLine.LHeadcountTab)
            ? qRosterLine.LHeadcountTab
            : qRosterPhrase(qRosterLine.LHeadcountKind switch
            {
                LHeadcountKind.LHeadcountKindEdit => "Roster.Kind.Edit",
                LHeadcountKind.LHeadcountKindFix => "Roster.Kind.Fix",
                LHeadcountKind.LHeadcountKindAudio => "Roster.Kind.Audio",
                LHeadcountKind.LHeadcountKindConversion => "Roster.Kind.Convert",
                LHeadcountKind.LHeadcountKindCombination => "Roster.Kind.Merge",
                _ => "Roster.Kind.Split",
            });
        return string.Format(qRosterPhrase("Roster.Lineage.Step"), qRosterTab);
    }

    private static string QRosterTitleFormat(LHeadcountSheet qRosterSheet, Func<string, string> qRosterPhrase) =>
        qRosterSheet.LHeadcountOpeningPresence
            ? string.Format(qRosterPhrase(qRosterSheet.LHeadcountInputNumber == 1
                ? "Roster.Card.One" : "Roster.Card.Many"),
                new DateTime(qRosterSheet.LHeadcountOpening), qRosterSheet.LHeadcountInputNumber)
            : string.Format(qRosterPhrase(qRosterSheet.LHeadcountInputNumber == 1
                ? "Roster.Summary.FileOne" : "Roster.Summary.FileMany"),
                qRosterSheet.LHeadcountInputNumber);
}
