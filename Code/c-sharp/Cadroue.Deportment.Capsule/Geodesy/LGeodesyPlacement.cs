namespace Cadroue.Capsule;

internal static class LGeodesyPlacement
{
    internal static bool LGeodesyPlacementValidate(LGeodesyBounds lGeodesyBounds) =>
        double.IsFinite(lGeodesyBounds.LGeodesyBoundsAbscissa)
        && double.IsFinite(lGeodesyBounds.LGeodesyBoundsOrdinate)
        && double.IsFinite(lGeodesyBounds.LGeodesyBoundsWidth)
        && double.IsFinite(lGeodesyBounds.LGeodesyBoundsHeight)
        && lGeodesyBounds.LGeodesyBoundsWidth >= 0
        && lGeodesyBounds.LGeodesyBoundsHeight >= 0;

    internal static LGeodesyBounds LGeodesyPlacementBuild(
        LGeodesyBounds lGeodesyCurrentBounds,
        LGeodesyBounds? lGeodesyBounds,
        LGeodesyBounds lGeodesySystemArea,
        double lWindowMinimumWidth,
        double lWindowMinimumHeight)
    {
        LGeodesyBounds lGeodesyStoredBounds = lGeodesyBounds
            ?? new LGeodesyBounds(double.NaN, double.NaN, double.NaN, double.NaN);
        double lGeodesyLeftEdge = double.IsFinite(lGeodesyStoredBounds.LGeodesyBoundsAbscissa)
            ? lGeodesyStoredBounds.LGeodesyBoundsAbscissa
            : double.IsFinite(lGeodesyCurrentBounds.LGeodesyBoundsAbscissa)
                ? lGeodesyCurrentBounds.LGeodesyBoundsAbscissa
                : lGeodesySystemArea.LGeodesyBoundsAbscissa;
        double lGeodesyTopEdge = double.IsFinite(lGeodesyStoredBounds.LGeodesyBoundsOrdinate)
            ? lGeodesyStoredBounds.LGeodesyBoundsOrdinate
            : double.IsFinite(lGeodesyCurrentBounds.LGeodesyBoundsOrdinate)
                ? lGeodesyCurrentBounds.LGeodesyBoundsOrdinate
                : lGeodesySystemArea.LGeodesyBoundsOrdinate;
        double lGeodesyPlacementWidth = double.IsFinite(lGeodesyStoredBounds.LGeodesyBoundsWidth)
            && lGeodesyStoredBounds.LGeodesyBoundsWidth > 0
            ? lGeodesyStoredBounds.LGeodesyBoundsWidth
            : Math.Max(lGeodesyCurrentBounds.LGeodesyBoundsWidth, lWindowMinimumWidth);
        double lGeodesyPlacementHeight = double.IsFinite(lGeodesyStoredBounds.LGeodesyBoundsHeight)
            && lGeodesyStoredBounds.LGeodesyBoundsHeight > 0
            ? lGeodesyStoredBounds.LGeodesyBoundsHeight
            : Math.Max(lGeodesyCurrentBounds.LGeodesyBoundsHeight, lWindowMinimumHeight);
        return new LGeodesyBounds(lGeodesyLeftEdge, lGeodesyTopEdge, lGeodesyPlacementWidth, lGeodesyPlacementHeight);
    }

    internal static int[] LGeodesyPlacementPrepare(LGeodesyBounds lGeodesyBounds, LGeodesyScale lGeodesyScale) =>
    [
        LGeodesyPlacementAdjust(Math.Floor(
            lGeodesyBounds.LGeodesyBoundsAbscissa * lGeodesyScale.LGeodesyScaleAbscissa)),
        LGeodesyPlacementAdjust(Math.Floor(
            lGeodesyBounds.LGeodesyBoundsOrdinate * lGeodesyScale.LGeodesyScaleOrdinate)),
        LGeodesyPlacementAdjust(Math.Ceiling(
            (lGeodesyBounds.LGeodesyBoundsAbscissa + lGeodesyBounds.LGeodesyBoundsWidth)
            * lGeodesyScale.LGeodesyScaleAbscissa)),
        LGeodesyPlacementAdjust(Math.Ceiling(
            (lGeodesyBounds.LGeodesyBoundsOrdinate + lGeodesyBounds.LGeodesyBoundsHeight)
            * lGeodesyScale.LGeodesyScaleOrdinate)),
    ];

    internal static LGeodesyBounds LGeodesyPlacementSelect(
        LGeodesyBounds lGeodesySystemArea,
        (LGeodesyArea LGeodesyWork, LGeodesyScale LGeodesyScale)? lGeodesyMonitorWork,
        (LGeodesyArea LGeodesyWork, LGeodesyScale LGeodesyScale)? lGeodesyCurrentWork) =>
        (lGeodesyMonitorWork ?? lGeodesyCurrentWork) is { } lGeodesyMonitor
            ? LGeodesyPlacementNormalize(lGeodesyMonitor.LGeodesyWork, lGeodesyMonitor.LGeodesyScale)
            : lGeodesySystemArea;

    internal static LGeodesyBounds LGeodesyPlacementClamp(
        LGeodesyBounds lGeodesyBounds,
        LGeodesyBounds lGeodesyWork,
        double lWindowMinimumWidth,
        double lWindowMinimumHeight,
        double lWindowMaximumWidth,
        double lWindowMaximumHeight)
    {
        double lWindowWidthLimit = double.IsFinite(lWindowMaximumWidth)
            ? Math.Min(lWindowMaximumWidth, lGeodesyWork.LGeodesyBoundsWidth)
            : lGeodesyWork.LGeodesyBoundsWidth;
        double lWindowHeightLimit = double.IsFinite(lWindowMaximumHeight)
            ? Math.Min(lWindowMaximumHeight, lGeodesyWork.LGeodesyBoundsHeight)
            : lGeodesyWork.LGeodesyBoundsHeight;
        double lWindowWidth = Math.Min(
            Math.Max(lGeodesyBounds.LGeodesyBoundsWidth, lWindowMinimumWidth), lWindowWidthLimit);
        double lWindowHeight = Math.Min(
            Math.Max(lGeodesyBounds.LGeodesyBoundsHeight, lWindowMinimumHeight), lWindowHeightLimit);
        double lWindowLeftEdge = LGeodesyPlacementClamp(
            lGeodesyBounds.LGeodesyBoundsAbscissa,
            lGeodesyWork.LGeodesyBoundsAbscissa,
            lGeodesyWork.LGeodesyBoundsAbscissa + lGeodesyWork.LGeodesyBoundsWidth - lWindowWidth);
        double lWindowTop = LGeodesyPlacementClamp(
            lGeodesyBounds.LGeodesyBoundsOrdinate,
            lGeodesyWork.LGeodesyBoundsOrdinate,
            lGeodesyWork.LGeodesyBoundsOrdinate + lGeodesyWork.LGeodesyBoundsHeight - lWindowHeight);
        return new LGeodesyBounds(lWindowLeftEdge, lWindowTop, lWindowWidth, lWindowHeight);
    }

    internal static LGeodesyTarget LGeodesyPlacementResolve(
        double? lGeodesyAbscissa,
        double? lGeodesyOrdinate,
        double lGeodesyWidth,
        double lGeodesyHeight,
        double lWindowMinimumWidth,
        double lWindowMinimumHeight,
        LGeodesyBounds lGeodesyWork)
    {
        double lGeodesyPlacementWidth = LGeodesyPlacementClamp(
            lGeodesyWidth, lWindowMinimumWidth, lGeodesyWork.LGeodesyBoundsWidth);
        double lGeodesyPlacementHeight = LGeodesyPlacementClamp(
            lGeodesyHeight, lWindowMinimumHeight, lGeodesyWork.LGeodesyBoundsHeight);
        if (lGeodesyAbscissa is not { } lGeodesyLeftEdge || lGeodesyOrdinate is not { } lGeodesyTopEdge)
        {
            return new LGeodesyTarget(lGeodesyPlacementWidth, lGeodesyPlacementHeight, null, null);
        }

        return new LGeodesyTarget(
            lGeodesyPlacementWidth,
            lGeodesyPlacementHeight,
            LGeodesyPlacementClamp(
                lGeodesyLeftEdge,
                lGeodesyWork.LGeodesyBoundsAbscissa,
                lGeodesyWork.LGeodesyBoundsAbscissa + lGeodesyWork.LGeodesyBoundsWidth - lGeodesyPlacementWidth),
            LGeodesyPlacementClamp(
                lGeodesyTopEdge,
                lGeodesyWork.LGeodesyBoundsOrdinate,
                lGeodesyWork.LGeodesyBoundsOrdinate + lGeodesyWork.LGeodesyBoundsHeight - lGeodesyPlacementHeight));
    }

    internal static LGeodesyBounds LGeodesyPlacementNormalize(LGeodesyArea lGeodesyWork, LGeodesyScale lGeodesyScale) =>
        new(
            (double)lGeodesyWork.LGeodesyAreaAbscissa / lGeodesyScale.LGeodesyScaleAbscissa,
            (double)lGeodesyWork.LGeodesyAreaOrdinate / lGeodesyScale.LGeodesyScaleOrdinate,
            (double)lGeodesyWork.LGeodesyAreaWidth / lGeodesyScale.LGeodesyScaleAbscissa,
            (double)lGeodesyWork.LGeodesyAreaHeight / lGeodesyScale.LGeodesyScaleOrdinate);

    private static double LGeodesyPlacementClamp(
        double lGeodesyValue, double lGeodesyLowLimit, double lGeodesyHighLimit) =>
        double.IsNaN(lGeodesyValue)
            ? lGeodesyLowLimit
            : Math.Max(lGeodesyLowLimit, Math.Min(lGeodesyValue, lGeodesyHighLimit));

    private static int LGeodesyPlacementAdjust(double lGeodesyValue) =>
        double.IsNaN(lGeodesyValue)
            ? 0
            : checked((int)Math.Clamp(Math.Truncate(lGeodesyValue), int.MinValue, int.MaxValue));
}
