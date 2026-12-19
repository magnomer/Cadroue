namespace Cadroue.Capsule;

internal static class LCellarCatalogue
{
    internal static LCellarLookup<Entry> LCellarCatalogueFind<Entry>(IReadOnlyList<LCellarEntry> lCellarEntries)
        where Entry : LCellarEntry
    {
        if (typeof(Entry) == typeof(LCellarPlacement) || typeof(Entry) == typeof(LCellarShelf)
            || typeof(Entry) == typeof(LCellarPane))
        {
            return new(null, LCellarFinding.LCellarFindingAbsence, LCellarKey.LCellarEmptyValue);
        }

        foreach (LCellarEntry lCellarEntry in lCellarEntries)
        {
            if (lCellarEntry is Entry lCellarSelection)
            {
                return new(lCellarSelection, LCellarFinding.LCellarFindingFound, LCellarKey.LCellarEmptyValue);
            }
        }

        return new(null, LCellarFinding.LCellarFindingAbsence, LCellarKey.LCellarEmptyValue);
    }

    internal static LCellarLookup<LCellarPlacement> LCellarCatalogueFind(
        IReadOnlyList<LCellarEntry> lCellarEntries,
        LCellarWindow lCellarWindow)
    {
        foreach (LCellarEntry lCellarEntry in lCellarEntries)
        {
            if (lCellarEntry is LCellarPlacement lCellarPlacement
                && lCellarPlacement.LCellarPlacementTarget == lCellarWindow)
            {
                return new(lCellarPlacement, LCellarFinding.LCellarFindingFound, LCellarKey.LCellarEmptyValue);
            }
        }

        return new(null, LCellarFinding.LCellarFindingAbsence, LCellarKey.LCellarEmptyValue);
    }

    internal static LCellarLookup<LCellarShelf> LCellarCatalogueFind(
        IReadOnlyList<LCellarEntry> lCellarEntries,
        string lCellarKey)
    {
        foreach (LCellarEntry lCellarEntry in lCellarEntries)
        {
            if (lCellarEntry is LCellarShelf lCellarShelf
                && string.Equals(lCellarShelf.LCellarGroupKey, lCellarKey, StringComparison.Ordinal))
            {
                return new(lCellarShelf, LCellarFinding.LCellarFindingFound, LCellarKey.LCellarEmptyValue);
            }
        }

        return new(null, LCellarFinding.LCellarFindingAbsence, LCellarKey.LCellarEmptyValue);
    }

    internal static LCellarLookup<LCellarPane> LCellarCatalogueFind(
        IReadOnlyList<LCellarEntry> lCellarEntries,
        string lCellarScene,
        int lCellarTab,
        int lCellarPanel)
    {
        foreach (LCellarEntry lCellarEntry in lCellarEntries)
        {
            if (lCellarEntry is LCellarPane lCellarPane
                && LCellarCatalogueMatch(lCellarPane, lCellarScene, lCellarTab, lCellarPanel))
            {
                return new(lCellarPane, LCellarFinding.LCellarFindingFound, LCellarKey.LCellarEmptyValue);
            }
        }

        return new(null, LCellarFinding.LCellarFindingAbsence, LCellarKey.LCellarEmptyValue);
    }

    internal static void LCellarCatalogueSet(List<LCellarEntry> lCellarEntries, LCellarEntry lCellarEntry)
    {
        int lCellarIndex = lCellarEntries.FindIndex(lCellarIncumbent =>
            LCellarCatalogueMatch(lCellarIncumbent, lCellarEntry));
        if (lCellarIndex < 0)
        {
            lCellarEntries.Add(lCellarEntry);
        }
        else
        {
            lCellarEntries.RemoveAt(lCellarIndex);
            lCellarEntries.Insert(lCellarIndex, lCellarEntry);
        }
    }

    private static bool LCellarCatalogueMatch(LCellarEntry lCellarSubject, LCellarEntry lCellarCounterpart) =>
        lCellarSubject.GetType() == lCellarCounterpart.GetType()
        && (lCellarSubject, lCellarCounterpart) switch
        {
            (LCellarPlacement lCellarPlacementSubject, LCellarPlacement lCellarPlacementCounterpart) =>
                lCellarPlacementSubject.LCellarPlacementTarget == lCellarPlacementCounterpart.LCellarPlacementTarget,
            (LCellarShelf lCellarGroupSubject, LCellarShelf lCellarGroupCounterpart) =>
                string.Equals(
                    lCellarGroupSubject.LCellarGroupKey, lCellarGroupCounterpart.LCellarGroupKey,
                    StringComparison.Ordinal),
            (LCellarPane lCellarPaneSubject, LCellarPane lCellarPaneCounterpart) => LCellarCatalogueMatch(
                lCellarPaneSubject, lCellarPaneCounterpart.LCellarPaneScene, lCellarPaneCounterpart.LCellarPaneTab,
                lCellarPaneCounterpart.LCellarPanePanel),
            _ => true,
        };

    private static bool LCellarCatalogueMatch(
        LCellarPane lCellarPane, string lCellarScene, int lCellarTab, int lCellarPanel) =>
        string.Equals(lCellarPane.LCellarPaneScene, lCellarScene, StringComparison.Ordinal)
        && lCellarPane.LCellarPaneTab == lCellarTab
        && lCellarPane.LCellarPanePanel == lCellarPanel;
}
