namespace Cadroue.Capsule;

internal static class LSkylineTrace
{
    private const double LSkylineLevelMaximum = 65535.0;

    internal static IReadOnlyList<LSkylinePoint> LSkylineTraceResolve(LSkylineQuery? lSkylineQuery)
    {
        if (lSkylineQuery is null || lSkylineQuery.LSkylineQueryLevels is null
            || lSkylineQuery.LSkylineQueryLevels.Count == 0
            || !double.IsFinite(lSkylineQuery.LSkylineQueryAbscissa)
            || !double.IsFinite(lSkylineQuery.LSkylineQueryMiddle)
            || !double.IsFinite(lSkylineQuery.LSkylineQueryReach))
        {
            return [];
        }

        IReadOnlyList<ushort> lSkylineLevels = lSkylineQuery.LSkylineQueryLevels;
        var lSkylinePoints = new List<LSkylinePoint>(2 * lSkylineLevels.Count);
        int lSkylineIndex = 0;
        foreach (ushort lSkylineLevel in lSkylineLevels)
        {
            lSkylinePoints.Add(new LSkylinePoint(
                lSkylineQuery.LSkylineQueryAbscissa + lSkylineIndex,
                lSkylineQuery.LSkylineQueryMiddle
                - ((double)lSkylineLevel / LSkylineLevelMaximum * lSkylineQuery.LSkylineQueryReach)));
            lSkylineIndex++;
        }

        lSkylineIndex = lSkylineLevels.Count - 1;
        foreach (ushort lSkylineLevel in lSkylineLevels.Reverse())
        {
            lSkylinePoints.Add(new LSkylinePoint(
                lSkylineQuery.LSkylineQueryAbscissa + lSkylineIndex,
                lSkylineQuery.LSkylineQueryMiddle
                + ((double)lSkylineLevel / LSkylineLevelMaximum * lSkylineQuery.LSkylineQueryReach)));
            lSkylineIndex--;
        }

        return lSkylinePoints;
    }
}
