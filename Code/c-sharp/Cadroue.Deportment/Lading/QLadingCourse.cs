using System.Collections;
using System.Collections.ObjectModel;
using System.IO;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QLadingCourse
{
    internal static void QLadingCourseBuild(
        ObservableCollection<QLadingRow> lLadingRowList, LLadingReading? lLadingReading,
        LLadingSelection? lLadingSelection, string lLadingLabel)
    {
        lLadingRowList.Clear();
        IReadOnlyList<LLadingRow> lLadingEntryList = lLadingReading?.LLadingReadingEntries ?? [];
        HashSet<ulong> lLadingNumberList = new(lLadingSelection?.LLadingSelectionNumbers ?? []);
        foreach (LLadingRow lLadingItem in lLadingEntryList)
        {
            string lLadingTitle = Path.GetFileName(lLadingItem.LLadingRowPath);
            bool lLadingSelectionFlag = lLadingReading is { LLadingNumberPresence: true }
                ? lLadingReading.LLadingReadingNumber == lLadingItem.LLadingRowNumber
                : lLadingNumberList.Contains(lLadingItem.LLadingRowNumber);
            lLadingRowList.Add(new QLadingRow
            {
                QLadingRowNumber = lLadingItem.LLadingRowNumber,
                QLadingRowPath = lLadingItem.LLadingRowPath,
                QLadingRowTitle = lLadingTitle,
                QLadingRowTip = lLadingItem.LLadingRowSeal
                    ? lLadingItem.LLadingRowPath + "\n" + lLadingLabel
                    : lLadingItem.LLadingRowPath,
                QLadingRowSeal = lLadingItem.LLadingRowSeal,
                QLadingRowSelection = lLadingSelectionFlag,
            });
        }
    }

    internal static void QLadingSelectionSync(
        IEnumerable<QLadingRow> lLadingRowList, IList lLadingSelectionList)
    {
        lLadingSelectionList.Clear();
        foreach (QLadingRow lLadingRow in lLadingRowList)
        {
            if (lLadingRow.QLadingRowSelection) { _ = lLadingSelectionList.Add(lLadingRow); }
        }
    }

    internal static string[] QLadingPathRead(IEnumerable<QLadingRow> lLadingRowList) =>
        lLadingRowList.Where(lLadingRow => lLadingRow.QLadingRowSelection)
            .Select(lLadingRow => lLadingRow.QLadingRowPath).ToArray();

    internal static ulong[] QLadingNumberRead(IEnumerable<QLadingRow> lLadingRowList) =>
        lLadingRowList.Where(lLadingRow => lLadingRow.QLadingRowSelection)
            .Select(lLadingRow => lLadingRow.QLadingRowNumber).ToArray();

    internal static ulong[] QLadingRemovalRead(IEnumerable<QLadingRow> lLadingRowList) =>
        lLadingRowList.Where(lLadingRow => lLadingRow.QLadingRowSelection && !lLadingRow.QLadingRowSeal)
            .Select(lLadingRow => lLadingRow.QLadingRowNumber).ToArray();

    internal static bool QLadingDragStart(
        IEnumerable<QLadingRow> lLadingRowList, QLadingRow? lLadingRow, double lLadingAbscissa,
        double lLadingOrdinate, bool lLadingModifier, ref QLadingDragState lLadingDragState)
    {
        lLadingDragState = default;
        if (lLadingRow is null || lLadingRow.QLadingRowSeal) { return false; }
        bool lLadingHold = lLadingRow.QLadingRowSelection
            && !lLadingModifier
            && lLadingRowList.Any(lLadingItem =>
                lLadingItem.QLadingRowSelection && !ReferenceEquals(lLadingItem, lLadingRow));
        lLadingDragState = new(lLadingAbscissa, lLadingOrdinate, lLadingRow, lLadingHold);
        return lLadingHold;
    }

    internal static string[]? QLadingDragMove(
        IEnumerable<QLadingRow> lLadingRowList, bool lLadingPressFlag, ref QLadingDragState lLadingDragState)
    {
        if (lLadingDragState.QLadingDragAbscissa is null) { return null; }
        if (!lLadingPressFlag)
        {
            lLadingDragState = default;
            return null;
        }

        QLadingRow? lLadingDragRow = lLadingDragState.QLadingDragRow;
        string[] lLadingPathList = lLadingDragRow is { QLadingRowSelection: true }
            ? lLadingRowList
                .Where(lLadingRow => lLadingRow.QLadingRowSelection && !lLadingRow.QLadingRowSeal)
                .Select(lLadingRow => lLadingRow.QLadingRowPath)
                .ToArray()
            : lLadingDragRow is { QLadingRowSeal: false } ? [lLadingDragRow.QLadingRowPath] : [];
        lLadingDragState = default;
        return lLadingPathList.Length > 0 ? lLadingPathList : null;
    }

    internal static bool QLadingDragClear(
        IEnumerable<QLadingRow> lLadingRowList, ref QLadingDragState lLadingDragState)
    {
        bool lLadingCollapse = false;
        if (lLadingDragState.QLadingDragHold && lLadingDragState.QLadingDragRow is { } lLadingRow)
        {
            foreach (QLadingRow lLadingItem in lLadingRowList)
            {
                lLadingItem.QLadingRowSelection = ReferenceEquals(lLadingItem, lLadingRow);
            }

            lLadingCollapse = true;
        }

        lLadingDragState = default;
        return lLadingCollapse;
    }
}
