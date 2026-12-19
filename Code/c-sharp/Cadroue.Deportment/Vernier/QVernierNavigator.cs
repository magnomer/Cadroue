using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QVernierNavigator
{
    internal const double QVernierRailTop = 3d;
    internal const double QVernierMapBar = 3d;
    internal const double QVernierLaneHeight = 20d;
    internal const double QVernierRulerGap = 2d;
    internal const double QVernierRulerBar = 4d;

    private const double QVernierHandleWidth = 12d;
    private const double QVernierGripWidth = 7d;
    private const double QVernierGripRate = 0.5d;
    private const double QVernierGripInset = 2.5d;
    private const double QVernierShadowDrop = 1.5d;
    private const double QVernierRimThickness = 3.5d;
    private const double QVernierBorderThickness = 1.2d;

    internal static void QVernierScopeApply(
        QVernierMapState lVernierMap,
        double lVernierEdge, double lVernierWidth, double lVernierRailHeight, double lVernierCanvasWidth)
    {
        double lVernierPaintHeight = Math.Max(0d, lVernierRailHeight - QVernierShadowDrop);
        if (lVernierWidth <= 0d || lVernierPaintHeight <= 0d)
        {
            QVernierScopeClear(lVernierMap);
            return;
        }

        double lVernierTop = QVernierRailTop;
        double lVernierBottom = lVernierTop + lVernierPaintHeight;
        double lVernierRight = lVernierEdge + lVernierWidth;
        double lVernierRadius = Math.Clamp(lVernierPaintHeight / 2d, 4d, 9d);
        double lVernierSideWidth = Math.Min(QVernierGripWidth, lVernierWidth);
        double lVernierGrabWidth = Math.Min(QVernierHandleWidth, lVernierWidth);
        double lVernierGripMargin = Math.Max(3d, lVernierPaintHeight * 0.25d);
        double lVernierGripOrigin = lVernierTop + lVernierGripMargin;
        (bool lVernierBodyPresence, double lVernierBodyEdge, double lVernierBodyTop,
            double lVernierBodyWidth, double lVernierBodyHeight, double lVernierBodyRadius,
            IReadOnlyList<QVernierDot> lVernierDotList) = QVernierBodyBuild(
                lVernierEdge, lVernierWidth, lVernierRailHeight, lVernierPaintHeight,
                lVernierGrabWidth, lVernierCanvasWidth, lVernierTop);

        lVernierMap.QVernierScopePresence = true;
        lVernierMap.QVernierScopeEdge = lVernierEdge;
        lVernierMap.QVernierScopeTop = lVernierTop;
        lVernierMap.QVernierScopeWidth = lVernierWidth;
        lVernierMap.QVernierScopeHeight = lVernierPaintHeight;
        lVernierMap.QVernierScopeRadius = lVernierRadius;
        lVernierMap.QVernierRimPresence =
            lVernierWidth > QVernierRimThickness && lVernierPaintHeight > QVernierRimThickness;
        lVernierMap.QVernierShadowTop = lVernierTop + QVernierShadowDrop;
        lVernierMap.QVernierSideWidth = lVernierSideWidth;
        lVernierMap.QVernierRightEdge = lVernierRight - lVernierSideWidth;
        lVernierMap.QVernierGripOrigin = lVernierGripOrigin;
        lVernierMap.QVernierGripLimit = Math.Max(lVernierGripOrigin, lVernierBottom - lVernierGripMargin);
        lVernierMap.QVernierLeftGrip = lVernierEdge + (lVernierSideWidth / 2d);
        lVernierMap.QVernierRightGrip = lVernierRight - (lVernierSideWidth / 2d);
        lVernierMap.QVernierBodyPresence = lVernierBodyPresence;
        lVernierMap.QVernierBodyEdge = lVernierBodyEdge;
        lVernierMap.QVernierBodyTop = lVernierBodyTop;
        lVernierMap.QVernierBodyWidth = lVernierBodyWidth;
        lVernierMap.QVernierBodyHeight = lVernierBodyHeight;
        lVernierMap.QVernierBodyRadius = lVernierBodyRadius;
        lVernierMap.QVernierShinePresence = lVernierWidth > 12d;
        lVernierMap.QVernierShineOrigin = lVernierEdge + 6d;
        lVernierMap.QVernierShineLimit = lVernierRight - 6d;
        lVernierMap.QVernierShineTop = lVernierTop + 1.5d;
        lVernierMap.QVernierBorderPresence =
            lVernierWidth > QVernierBorderThickness && lVernierPaintHeight > QVernierBorderThickness;
        QVernierCanvas.QVernierCollectionSync(lVernierMap.QVernierDotList, lVernierDotList);
    }

    internal static void QVernierScopeClear(QVernierMapState lVernierMap)
    {
        lVernierMap.QVernierScopePresence = false;
        lVernierMap.QVernierRimPresence = false;
        lVernierMap.QVernierBodyPresence = false;
        lVernierMap.QVernierShinePresence = false;
        lVernierMap.QVernierBorderPresence = false;
        QVernierCanvas.QVernierCollectionSync(lVernierMap.QVernierDotList, []);
    }

    internal static IReadOnlyList<QVernierSpan> QVernierCoverageBuild(
        IReadOnlyList<LMilestoneRange> lVernierCoverage,
        TimeSpan lVernierOrigin, TimeSpan lVernierLimit,
        double lVernierWidth, double lVernierTop, double lVernierHeight)
    {
        double lVernierSpanSeconds = (lVernierLimit - lVernierOrigin).TotalSeconds;
        if (lVernierSpanSeconds <= 0d || lVernierWidth <= 0d || lVernierCoverage.Count == 0)
            return [];

        List<QVernierSpan> lVernierList = new(lVernierCoverage.Count);
        foreach (LMilestoneRange lVernierRange in lVernierCoverage)
        {
            double lVernierEdge = Math.Clamp(
                QVernierCanvas.QVernierRatioRead(
                    (lVernierRange.LMilestoneOrigin - lVernierOrigin).TotalSeconds, lVernierSpanSeconds),
                0d, 1d) * lVernierWidth;
            double lVernierRight = Math.Clamp(
                QVernierCanvas.QVernierRatioRead(
                    (lVernierRange.LMilestoneLimit - lVernierOrigin).TotalSeconds, lVernierSpanSeconds),
                0d, 1d) * lVernierWidth;
            double lVernierScanWidth = Math.Min(
                Math.Max(1d, lVernierRight - lVernierEdge), Math.Max(0d, lVernierWidth - lVernierEdge));
            if (lVernierScanWidth <= 0d)
                continue;
            lVernierList.Add(new QVernierSpan(lVernierEdge, lVernierTop, lVernierScanWidth, lVernierHeight));
        }

        return lVernierList;
    }

    private static (bool, double, double, double, double, double, IReadOnlyList<QVernierDot>) QVernierBodyBuild(
        double lVernierEdge, double lVernierWidth, double lVernierRailHeight, double lVernierPaintHeight,
        double lVernierGrabWidth, double lVernierCanvasWidth, double lVernierTop)
    {
        double lVernierMoveHeight = Math.Clamp(lVernierRailHeight, 1d, 16d);
        double lVernierSpaceWidth = Math.Max(0d, lVernierWidth - (lVernierGrabWidth * 2d));
        if (lVernierSpaceWidth <= 0d)
            return (false, 0d, 0d, 0d, 0d, 0d, []);

        double lVernierMoveWidth = Math.Clamp(
            lVernierWidth * 0.42d, Math.Min(72d, lVernierSpaceWidth), Math.Min(320d, lVernierSpaceWidth));
        double lVernierCenter = lVernierEdge + ((lVernierWidth - lVernierMoveWidth) / 2d);
        double lVernierLeftMinimum = lVernierEdge + lVernierGrabWidth;
        double lVernierLeftMaximum = lVernierEdge + lVernierWidth - lVernierGrabWidth - lVernierMoveWidth;
        double lVernierMoveEdge = Math.Clamp(
            lVernierLeftMaximum < lVernierLeftMinimum
                ? lVernierCenter
                : Math.Clamp(lVernierCenter, lVernierLeftMinimum, lVernierLeftMaximum),
            0d, Math.Max(0d, lVernierCanvasWidth - lVernierMoveWidth));

        double lVernierGripWidth = Math.Min(lVernierMoveWidth, lVernierMoveWidth * QVernierGripRate);
        double lVernierGripHeight = Math.Min(lVernierMoveHeight, lVernierPaintHeight) - (QVernierGripInset * 2d);
        if (lVernierGripWidth <= 0d || lVernierGripHeight <= 0d)
            return (false, 0d, 0d, 0d, 0d, 0d, []);

        double lVernierGripEdge = lVernierMoveEdge + ((lVernierMoveWidth - lVernierGripWidth) / 2d);
        double lVernierGripTop = lVernierTop + QVernierGripInset;
        double lVernierBodyRadius = Math.Min(8d, lVernierGripHeight / 2d);

        int lVernierColumnCount = Math.Clamp((int)(lVernierGripWidth / 9d), 2, 10);
        double lVernierCenterOffset = (lVernierColumnCount - 1) / 2d;
        double lVernierDotOrdinate = lVernierGripTop + (lVernierGripHeight / 2d) - 1.3d;
        List<QVernierDot> lVernierDots = new(lVernierColumnCount);
        for (int lVernierColumn = 0; lVernierColumn < lVernierColumnCount; lVernierColumn++)
        {
            double lVernierDotCenter = lVernierGripEdge + (lVernierGripWidth / 2d)
                + ((lVernierColumn - lVernierCenterOffset) * 7d);
            if (lVernierDotCenter > lVernierGripEdge + 4d
                && lVernierDotCenter < lVernierGripEdge + lVernierGripWidth - 4d)
            {
                lVernierDots.Add(new QVernierDot(lVernierDotCenter - 1.3d, lVernierDotOrdinate));
            }
        }

        return (true, lVernierGripEdge, lVernierGripTop, lVernierGripWidth,
            lVernierGripHeight, lVernierBodyRadius, lVernierDots);
    }
}
