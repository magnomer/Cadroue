namespace Cadroue.Capsule;

internal static class LCellarFrame
{
    internal static LCellarPlacement LCellarFrameNormalize(LCellarPlacement lCellarPlacement) =>
        lCellarPlacement.LCellarPlacementTarget != LCellarWindow.LCellarMainFrame
            ? lCellarPlacement
            : lCellarPlacement with
            {
                LCellarPlacementWidth = LCellarFrameClamp(lCellarPlacement.LCellarPlacementWidth, 800, 4000, 1280),
                LCellarPlacementHeight = LCellarFrameClamp(lCellarPlacement.LCellarPlacementHeight, 400, 3000, 760),
            };

    internal static LCellarLookup<LCellarPlacement> LCellarFrameNormalize(
        LCellarLookup<LCellarPlacement> lCellarLookup) =>
        lCellarLookup.LCellarLookupEntry is { } lCellarEntry
            ? lCellarLookup with { LCellarLookupEntry = LCellarFrameNormalize(lCellarEntry) }
            : lCellarLookup;

    private static double LCellarFrameClamp(
        double lCellarValue,
        double lCellarMinimum,
        double lCellarMaximum,
        double lCellarFallback) =>
        double.IsFinite(lCellarValue)
            ? Math.Clamp(lCellarValue, lCellarMinimum, lCellarMaximum)
            : lCellarFallback;
}
