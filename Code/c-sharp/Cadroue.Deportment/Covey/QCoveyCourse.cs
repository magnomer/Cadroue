using System.Collections.ObjectModel;
using System.Globalization;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QCoveyCourse
{
    internal static QCoveyCaption QCoveyCaptionBuild(Func<string, string> lCoveyGlossary) => new(
        lCoveyGlossary("Group.Panel.HideTooltip"), lCoveyGlossary("Group.Panel.ShowTooltip"),
        lCoveyGlossary("Group.Manual.Label"), lCoveyGlossary("Group.Manual.Tooltip"),
        lCoveyGlossary("Group.Auto.Label"), lCoveyGlossary("Group.Auto.Tooltip"),
        lCoveyGlossary("Group.Strict.Label"), lCoveyGlossary("Group.Strict.Tooltip"),
        lCoveyGlossary("Group.Loose.Label"), lCoveyGlossary("Group.Loose.Tooltip"),
        lCoveyGlossary("Group.First.Label"), lCoveyGlossary("Group.First.Tooltip"),
        lCoveyGlossary("Group.NumberRemove.Label"), lCoveyGlossary("Group.NumberRemove.Tooltip"),
        lCoveyGlossary("Group.Sort.Tooltip"), lCoveyGlossary("Group.Rename.Tooltip"),
        lCoveyGlossary("Terms.Name"), lCoveyGlossary("Group.Remove.Tooltip"),
        lCoveyGlossary("Group.Item.RemoveTooltip"));

    internal static void QCoveyCardSync(
        ObservableCollection<QCoveyCard> lCoveyCardList,
        LCoveyBoard lCoveyView,
        QCoveyCaption lCoveyCaption)
    {
        LCoveyGroup[] lCoveyGroups = lCoveyView.LCoveyBoardGroups;
        if (lCoveyGroups.Length == 0)
        {
            lCoveyCardList.Clear();
            return;
        }

        bool lCoveyOrderFlag = lCoveyCardList.Count == lCoveyGroups.Length
            && lCoveyCardList.Zip(lCoveyGroups).All(lCoveyPair =>
                lCoveyPair.First.QCoveyCardId == lCoveyPair.Second.LCoveyGroupId);

        if (lCoveyOrderFlag)
        {
            foreach ((QCoveyCard lCoveyCard, LCoveyGroup lCoveyGroup) in lCoveyCardList.Zip(lCoveyGroups))
            {
                QCoveyCardApply(lCoveyCard, lCoveyGroup, lCoveyCaption);
            }
            return;
        }

        Dictionary<Guid, QCoveyCard> lCoveyTable = [];
        foreach (QCoveyCard lCoveyCard in lCoveyCardList)
        {
            _ = lCoveyTable.TryAdd(lCoveyCard.QCoveyCardId, lCoveyCard);
        }

        lCoveyCardList.Clear();
        foreach (LCoveyGroup lCoveyGroup in lCoveyGroups)
        {
            QCoveyCard lCoveyCard = lCoveyTable.TryGetValue(lCoveyGroup.LCoveyGroupId, out QCoveyCard? lCoveyFound)
                ? lCoveyFound
                : new QCoveyCard { QCoveyCardId = lCoveyGroup.LCoveyGroupId };
            QCoveyCardApply(lCoveyCard, lCoveyGroup, lCoveyCaption);
            lCoveyCardList.Add(lCoveyCard);
        }
    }

    private static void QCoveyCardApply(
        QCoveyCard lCoveyCard, LCoveyGroup lCoveyGroup, QCoveyCaption lCoveyCaption)
    {
        lCoveyCard.QCoveyCardName = lCoveyGroup.LCoveyGroupName;
        lCoveyCard.QCoveyCardLabel = string.Concat(lCoveyGroup.LCoveyGroupName, " ", lCoveyCaption.QCoveyRenameTip);
        lCoveyCard.QCoveyCardRemoval = string.Concat(lCoveyCaption.QCoveyDeleteTip, " ", lCoveyGroup.LCoveyGroupName);
        QCoveyRowSync(lCoveyCard.QCoveyRowList, lCoveyGroup.LCoveyGroupId, lCoveyGroup.LCoveyGroupPaths, lCoveyCaption);
    }

    private static void QCoveyRowSync(
        ObservableCollection<QCoveyRow> lCoveyRowList,
        Guid lCoveyGroupId,
        string[] lCoveyPaths,
        QCoveyCaption lCoveyCaption)
    {
        bool lCoveyOrderFlag = lCoveyRowList.Count == lCoveyPaths.Length
            && lCoveyRowList.Zip(lCoveyPaths).All(lCoveyPair =>
                string.Equals(lCoveyPair.First.QCoveyRowPath, lCoveyPair.Second, StringComparison.Ordinal));

        if (lCoveyOrderFlag) { return; }

        lCoveyRowList.Clear();
        int lCoveyPosition = 0;
        foreach (string lCoveyPath in lCoveyPaths)
        {
            string lCoveyName = Path.GetFileName(lCoveyPath);
            lCoveyRowList.Add(new QCoveyRow
            {
                QCoveyRowGroup = lCoveyGroupId,
                QCoveyRowPath = lCoveyPath,
                QCoveyRowName = string.IsNullOrEmpty(lCoveyName) ? lCoveyPath : lCoveyName,
                QCoveyRowOrdinal = (++lCoveyPosition).ToString(CultureInfo.CurrentCulture),
                QCoveyRowRemoval = string.Concat(lCoveyCaption.QCoveyRowTip, " ", lCoveyPath),
            });
        }
    }

    internal static int QCoveySlotResolve<QCoveyElement>(
        double lCoveyOrdinate,
        int lCoveyCount,
        Func<int, QCoveyElement?>? lCoveyItemReader,
        Func<QCoveyElement, (double Top, double Height)>? lCoveySpanReader)
        where QCoveyElement : class
    {
        if (lCoveyItemReader is null || lCoveySpanReader is null) { return lCoveyCount; }
        for (int lCoveyIndex = 0; lCoveyIndex < lCoveyCount; lCoveyIndex++)
        {
            if (lCoveyItemReader(lCoveyIndex) is { } lCoveyElement)
            {
                (double lCoveyTop, double lCoveyHeight) = lCoveySpanReader(lCoveyElement);
                if (lCoveyOrdinate < lCoveyTop + (lCoveyHeight / 2.0)) { return lCoveyIndex; }
            }
        }

        return lCoveyCount;
    }

    internal static string QCoveyNameBuild(Func<string, string> lCoveyGlossary, int lCoveyCount) =>
        string.Format(CultureInfo.CurrentCulture, lCoveyGlossary("Group.Default.Name"), lCoveyCount + 1);

    internal static int QCoveyIndexResolve(QCoveyCard lCoveyTarget, QCoveyTransfer lCoveyTransfer, int lCoveySlot)
    {
        if (lCoveyTransfer.QCoveyTransferGroup != lCoveyTarget.QCoveyCardId) { return lCoveySlot; }
        int lCoveySourceIndex = 0;
        foreach (QCoveyRow lCoveyRow in lCoveyTarget.QCoveyRowList)
        {
            if (string.Equals(
                lCoveyRow.QCoveyRowPath,
                lCoveyTransfer.QCoveyTransferPath,
                StringComparison.OrdinalIgnoreCase))
            {
                return lCoveySourceIndex < lCoveySlot ? lCoveySlot - 1 : lCoveySlot;
            }
            lCoveySourceIndex++;
        }

        return lCoveySlot;
    }

    internal static bool QCoveyBoardMatch(
        IReadOnlyList<QCoveyCard> lCoveyCardList,
        LCoveyBoard lCoveyView,
        bool lCoveyAutoState,
        bool lCoveyStrictState,
        bool lCoveyFirstState)
    {
        if (lCoveyAutoState != (lCoveyView.LCoveyBoardMode == LCoveyMode.LCoveyModeAuto)
            || lCoveyStrictState != (lCoveyView.LCoveyBoardCriterion == LCoveyMatchMode.LCoveyStrictMode)
            || lCoveyFirstState != (lCoveyView.LCoveyBoardNaming == LCoveyNaming.LCoveyFirstNaming)
            || lCoveyCardList.Count != lCoveyView.LCoveyBoardGroups.Length)
        { return false; }

        foreach ((QCoveyCard lCoveyCard, LCoveyGroup lCoveyGroup) in lCoveyCardList.Zip(lCoveyView.LCoveyBoardGroups))
        {
            if (lCoveyCard.QCoveyCardId != lCoveyGroup.LCoveyGroupId
                || !string.Equals(lCoveyCard.QCoveyCardName, lCoveyGroup.LCoveyGroupName, StringComparison.Ordinal)
                || lCoveyCard.QCoveyRowList.Count != lCoveyGroup.LCoveyGroupPaths.Length)
            { return false; }

            foreach ((QCoveyRow lCoveyRow, string lCoveyPath) in
                lCoveyCard.QCoveyRowList.Zip(lCoveyGroup.LCoveyGroupPaths))
            {
                if (!string.Equals(lCoveyRow.QCoveyRowPath, lCoveyPath, StringComparison.Ordinal))
                { return false; }
            }
        }

        return true;
    }
}
