using System.Collections.ObjectModel;
using System.Globalization;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QLadderCourse
{
    internal static QLadderCaption QLadderCaptionBuild(Func<string, string> lLadderPhrase) => new(
        lLadderPhrase("Section.Panel.HideTooltip"),
        lLadderPhrase("Section.Panel.ShowTooltip"),
        lLadderPhrase("Section.Sort.Tooltip"),
        lLadderPhrase("Section.Delete.Tooltip"),
        lLadderPhrase("Section.RemoveAll.Tooltip"),
        lLadderPhrase("Section.Toggle.Tooltip"));

    internal static bool QLadderOrderCheck(ObservableCollection<QLadderRow> lLadderRowList,
        LEpisodeSection[] lLadderSections) =>
        lLadderRowList.Count == lLadderSections.Length && lLadderRowList.Zip(lLadderSections)
            .All(lLadderPair => lLadderPair.First.QLadderRowId == lLadderPair.Second.LEpisodeIdentity);

    internal static void QLadderSelectionApply(ObservableCollection<QLadderRow> lLadderRowList,
        LEpisodeView lLadderView)
    {
        HashSet<ulong> lLadderSelection = new(lLadderView.LEpisodeSelection);
        foreach (QLadderRow lLadderEntry in lLadderRowList)
            lLadderEntry.QLadderRowSelection = lLadderSelection.Contains(lLadderEntry.QLadderRowId);
    }

    internal static QLadderSelection QLadderSelectionBuild(
        LEpisodeView lLadderView, ulong lLadderId, bool lLadderShift, bool lLadderControl)
    {
        LEpisodeSection[] lLadderSections = lLadderView.LEpisodeSections;
        int lLadderIndex = Array.FindIndex(
            lLadderSections, lLadderEntry => lLadderEntry.LEpisodeIdentity == lLadderId);
        if (lLadderIndex < 0 || (!lLadderShift && !lLadderControl))
        {
            return new([lLadderId], true, lLadderId);
        }

        if (lLadderShift)
        {
            int lLadderAnchorIndex = lLadderView.LEpisodeAnchorPresence
                ? Array.FindIndex(
                    lLadderSections, lLadderEntry => lLadderEntry.LEpisodeIdentity == lLadderView.LEpisodeAnchor)
                : -1;
            bool lLadderAnchorFlag = lLadderAnchorIndex >= 0;
            int lLadderOriginIndex = Math.Min(lLadderAnchorFlag ? lLadderAnchorIndex : lLadderIndex, lLadderIndex);
            int lLadderEndIndex = Math.Max(lLadderAnchorFlag ? lLadderAnchorIndex : lLadderIndex, lLadderIndex);
            ulong[] lLadderItems = lLadderSections
                .Skip(lLadderOriginIndex)
                .Take(lLadderEndIndex - lLadderOriginIndex + 1)
                .Select(lLadderEntry => lLadderEntry.LEpisodeIdentity)
                .ToArray();
            return new(lLadderItems, true, lLadderAnchorFlag ? lLadderView.LEpisodeAnchor : lLadderId);
        }

        HashSet<ulong> lLadderChoice = new(lLadderView.LEpisodeSelection);
        bool lLadderAddition = lLadderChoice.Add(lLadderId);
        if (!lLadderAddition) { _ = lLadderChoice.Remove(lLadderId); }
        ulong[] lLadderSelectionList = lLadderSections
            .Select(lLadderEntry => lLadderEntry.LEpisodeIdentity)
            .Where(lLadderChoice.Contains)
            .ToArray();
        if (lLadderAddition) { return new(lLadderSelectionList, true, lLadderId); }
        if (lLadderView.LEpisodeAnchorPresence
            && lLadderView.LEpisodeAnchor != lLadderId
            && lLadderChoice.Contains(lLadderView.LEpisodeAnchor))
        {
            return new(lLadderSelectionList, true, lLadderView.LEpisodeAnchor);
        }
        return lLadderSelectionList.Length > 0
            ? new(lLadderSelectionList, true, lLadderSelectionList.LastOrDefault())
            : new(lLadderSelectionList, false, 0UL);
    }

    internal static void QLadderRowSync(
        ObservableCollection<QLadderRow> lLadderRowList,
        LEpisodeView lLadderView, bool lLadderOrderFlag,
        Func<string, string> lLadderNameRule,
        Func<LHourglassReading, string> lLadderTimeRule,
        Func<LHourglassReading, LHourglassReading, string> lLadderSpanRule,
        IReadOnlyList<string> lLadderPalette)
    {
        if (lLadderView.LEpisodeSections.Length == 0)
        {
            lLadderRowList.Clear();
            return;
        }

        HashSet<ulong> lLadderSelection = new(lLadderView.LEpisodeSelection);
        LEpisodeSection[] lLadderSections = lLadderView.LEpisodeSections;
        if (lLadderOrderFlag)
        {
            int lLadderIndex = 0;
            foreach ((QLadderRow lLadderRow, LEpisodeSection lLadderSection) in lLadderRowList.Zip(lLadderSections))
            {
                QLadderRowApply(
                    lLadderRow, lLadderSection, lLadderIndex++,
                    lLadderSelection.Contains(lLadderSection.LEpisodeIdentity),
                    lLadderNameRule, lLadderTimeRule, lLadderSpanRule, lLadderPalette);
            }
            return;
        }

        Dictionary<ulong, QLadderRow> lLadderTable = [];
        foreach (QLadderRow lLadderRow in lLadderRowList)
        {
            _ = lLadderTable.TryAdd(lLadderRow.QLadderRowId, lLadderRow);
        }

        lLadderRowList.Clear();
        int lLadderPosition = 0;
        foreach (LEpisodeSection lLadderSection in lLadderSections)
        {
            QLadderRow lLadderRow = lLadderTable.TryGetValue(
                lLadderSection.LEpisodeIdentity, out QLadderRow? lLadderFound)
                ? lLadderFound
                : new QLadderRow { QLadderRowId = lLadderSection.LEpisodeIdentity };
            QLadderRowApply(
                lLadderRow, lLadderSection, lLadderPosition++,
                lLadderSelection.Contains(lLadderSection.LEpisodeIdentity),
                lLadderNameRule, lLadderTimeRule, lLadderSpanRule, lLadderPalette);
            lLadderRowList.Add(lLadderRow);
        }
    }

    internal static void QLadderMarkerClear(IEnumerable<QLadderRow> lLadderRowList)
    {
        foreach (QLadderRow lLadderRow in lLadderRowList)
        {
            if (lLadderRow.QLadderRowMarker != 0)
            {
                lLadderRow.QLadderRowMarker = 0;
            }
        }
    }

    internal static int QLadderTargetResolve(double lLadderOrdinate, double lLadderHeight, int lLadderCount)
    {
        if (lLadderCount <= 0 || lLadderHeight <= 0) { return -1; }
        if (lLadderOrdinate <= 0) { return 0; }
        double lLadderScale = lLadderOrdinate * lLadderCount;
        int lLadderIndex = 0;
        while (lLadderIndex < lLadderCount - 1 && (lLadderIndex + 1) * lLadderHeight <= lLadderScale)
        {
            lLadderIndex++;
        }
        return lLadderIndex;
    }

    internal static void QLadderMarkerSet(
        IEnumerable<QLadderRow> lLadderRowList, int lLadderSourceIndex, int lLadderTargetIndex)
    {
        int lLadderIndex = 0;
        foreach (QLadderRow lLadderRow in lLadderRowList)
        {
            int lLadderMarker = lLadderIndex != lLadderTargetIndex || lLadderTargetIndex == lLadderSourceIndex
                ? 0
                : lLadderTargetIndex < lLadderSourceIndex ? 1 : 2;
            if (lLadderRow.QLadderRowMarker != lLadderMarker)
            {
                lLadderRow.QLadderRowMarker = lLadderMarker;
            }
            lLadderIndex++;
        }
    }

    internal static bool QLadderDragCheck(
        double lLadderAbscissa, double lLadderOrdinate, double lLadderOriginAbscissa, double lLadderOriginOrdinate,
        double lLadderWidth, double lLadderHeight) =>
        Math.Abs(lLadderAbscissa - lLadderOriginAbscissa) >= lLadderWidth
        || Math.Abs(lLadderOrdinate - lLadderOriginOrdinate) >= lLadderHeight;

    internal static TimeSpan? QLadderSpanRead(LHourglassReading lLadderOrigin, LHourglassReading lLadderEnd)
    {
        TimeSpan lLadderSpan = lLadderEnd.LHourglassSpan - lLadderOrigin.LHourglassSpan;
        if (lLadderEnd.LHourglassRemainder < lLadderOrigin.LHourglassRemainder)
        { lLadderSpan -= TimeSpan.FromTicks(1); }
        return lLadderSpan < TimeSpan.Zero ? null : lLadderSpan;
    }

    internal static string QLadderAffixFormat(string lLadderPrefix, string lLadderSuffix)
    {
        if (string.IsNullOrEmpty(lLadderPrefix) && string.IsNullOrEmpty(lLadderSuffix))
        {
            return string.Empty;
        }

        return string.IsNullOrEmpty(lLadderSuffix)
            ? string.Concat(" / ", lLadderPrefix)
            : string.Concat(" / ", lLadderPrefix, " / ", lLadderSuffix);
    }

    private static void QLadderRowApply(
        QLadderRow lLadderRow,
        LEpisodeSection lLadderSection,
        int lLadderIndex,
        bool lLadderSelection,
        Func<string, string> lLadderNameRule,
        Func<LHourglassReading, string> lLadderTimeRule,
        Func<LHourglassReading, LHourglassReading, string> lLadderSpanRule,
        IReadOnlyList<string> lLadderPalette)
    {
        string lLadderOrdinal = (lLadderIndex + 1).ToString(CultureInfo.CurrentCulture);
        bool lLadderTintFlag = string.IsNullOrEmpty(lLadderSection.LEpisodeName);
        int lLadderColor = (int)lLadderSection.LEpisodeColor;
        if (lLadderPalette.Count > 0)
        {
            while (lLadderColor >= lLadderPalette.Count) { lLadderColor -= lLadderPalette.Count; }
        }
        lLadderRow.QLadderRowColor = lLadderPalette.ElementAtOrDefault(lLadderColor) ?? "#FF2C6CCE";
        lLadderRow.QLadderRowOrdinal = lLadderOrdinal;
        lLadderRow.QLadderRowName = lLadderTintFlag ? lLadderNameRule(lLadderOrdinal) : lLadderSection.LEpisodeName;
        lLadderRow.QLadderRowTint = lLadderTintFlag;
        lLadderRow.QLadderRowAffix = QLadderAffixFormat(lLadderSection.LEpisodePrefix, lLadderSection.LEpisodeSuffix);
        lLadderRow.QLadderRowOrigin = lLadderTimeRule(lLadderSection.LEpisodeOrigin);
        lLadderRow.QLadderRowEnd = lLadderTimeRule(lLadderSection.LEpisodeEnd);
        lLadderRow.QLadderRowSpan = string.Concat(
            " (", lLadderSpanRule(lLadderSection.LEpisodeOrigin, lLadderSection.LEpisodeEnd), ")");
        lLadderRow.QLadderRowSelection = lLadderSelection;
        lLadderRow.QLadderRowShade = lLadderSection.LEpisodeShade == LEpisodeShade.LEpisodeShadeConcealment;
    }
}
