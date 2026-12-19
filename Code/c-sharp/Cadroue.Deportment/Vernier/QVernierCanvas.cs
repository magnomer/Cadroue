using System.Collections.ObjectModel;
using System.Globalization;
using Cadroue.Capsule;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QVernierCanvas
{
    private static readonly double[] QVernierTickSteps =
        [0.1, 0.25, 0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 1200, 1800, 3600];

    internal static void QVernierCursorApply(
        QVernierMapState lVernierMap, QVernierRulerState lVernierRuler,
        TimeSpan lVernierDuration, TimeSpan lVernierOrigin, TimeSpan lVernierLimit, TimeSpan lVernierCursor,
        Func<TimeSpan, string> lVernierFormatter)
    {
        if (lVernierDuration <= TimeSpan.Zero)
        {
            (lVernierMap.QVernierNeedlePresence, lVernierMap.QVernierNeedleAbscissa) = (false, 0d);
            QVernierNeedleClear(lVernierRuler);
            return;
        }

        double lVernierMapWidth = lVernierMap.QVernierWidth;
        bool lVernierMapPresence = lVernierMapWidth > 0d && lVernierMap.QVernierHeight > 0d;
        lVernierMap.QVernierNeedlePresence = lVernierMapPresence;
        lVernierMap.QVernierNeedleAbscissa = lVernierMapPresence
            ? Math.Clamp(QVernierRatioRead(lVernierCursor.TotalSeconds, lVernierDuration.TotalSeconds), 0d, 1d)
                * lVernierMapWidth
            : 0d;

        double lVernierRulerWidth = lVernierRuler.QVernierWidth;
        double lVernierRulerHeight = lVernierRuler.QVernierHeight;
        TimeSpan lVernierSpan = lVernierLimit - lVernierOrigin;
        if (lVernierSpan <= TimeSpan.Zero || lVernierRulerWidth <= 0d || lVernierRulerHeight <= 0d)
        {
            QVernierNeedleClear(lVernierRuler);
            return;
        }

        double lVernierCursorRatio = QVernierRatioRead(
            (lVernierCursor - lVernierOrigin).TotalSeconds, lVernierSpan.TotalSeconds);
        bool lVernierRulerPresence = lVernierCursorRatio >= 0d && lVernierCursorRatio <= 1d;
        double lVernierRulerAbscissa = lVernierRulerPresence ? lVernierCursorRatio * lVernierRulerWidth : 0d;
        string lVernierChipCaption = lVernierRulerPresence ? lVernierFormatter(lVernierCursor) : string.Empty;
        double lVernierChipWidth = Math.Max(30d, (lVernierChipCaption.Length * 6.5d) + 10d);
        lVernierRuler.QVernierNeedlePresence = lVernierRulerPresence;
        lVernierRuler.QVernierNeedleAbscissa = lVernierRulerAbscissa;
        lVernierRuler.QVernierChipCaption = lVernierChipCaption;
        lVernierRuler.QVernierChipEdge = lVernierRulerPresence
            ? Math.Clamp(
                lVernierRulerAbscissa - (lVernierChipWidth / 2d),
                2d,
                Math.Max(2d, lVernierRulerWidth - lVernierChipWidth - 2d))
            : 0d;
        lVernierRuler.QVernierChipTop = Math.Max(0d, lVernierRulerHeight - 19d);
    }

    internal static void QVernierCanvasApply(
        QVernierMapState lVernierMap, QVernierRulerState lVernierRuler,
        TimeSpan lVernierDuration, TimeSpan lVernierOrigin, TimeSpan lVernierLimit, TimeSpan lVernierCursor,
        IReadOnlyList<LEpisodeSection> lVernierSectionList, IReadOnlyList<ulong> lVernierSelectionList,
        IReadOnlyList<TimeSpan> lVernierNotchList, IReadOnlyList<LMilestoneRange> lVernierMapCoverage,
        IReadOnlyList<LMilestoneRange> lVernierRulerCoverage, uint lVernierNotchGap,
        Func<TimeSpan, TimeSpan, double, double, double, IReadOnlyList<LSkylinePoint>> lVernierWaveReader,
        Func<TimeSpan, string> lVernierFormatter,
        Func<IReadOnlyList<LSkylinePoint>, string> lVernierWaveFormatter,
        IReadOnlyList<string> lVernierPalette)
    {
        double lVernierMapWidth = lVernierMap.QVernierWidth;
        double lVernierMapHeight = lVernierMap.QVernierHeight;
        if (lVernierMapWidth > 0d && lVernierMapHeight > 0d)
        {
            double lVernierMapBase = Math.Max(
                0d, Math.Max(0d, lVernierMapHeight - 1d) - QVernierNavigator.QVernierMapBar);
            double lVernierRailTop = QVernierNavigator.QVernierRailTop;
            double lVernierRailHeight = Math.Max(0d, lVernierMapBase - 2d - lVernierRailTop);
            IReadOnlyList<LSkylinePoint> lVernierMapPoints = lVernierRailHeight > 0d
                ? lVernierWaveReader(
                    TimeSpan.Zero, lVernierDuration, lVernierMapWidth, lVernierRailTop, lVernierRailHeight)
                : [];
            lVernierMap.QVernierRailTop = lVernierRailTop;
            lVernierMap.QVernierRailHeight = lVernierRailHeight;
            lVernierMap.QVernierCoverageTop = lVernierMapBase;
            lVernierMap.QVernierWavePath = lVernierWaveFormatter(lVernierMapPoints);
            lVernierMap.QVernierWavePresence = lVernierMapPoints.Count > 0;
            if (lVernierDuration > TimeSpan.Zero && lVernierRailHeight > 0d)
            {
                double lVernierTotal = lVernierDuration.TotalSeconds;
                QVernierCollectionSync(lVernierMap.QVernierBandList, QVernierBandBuild(
                    lVernierSectionList, lVernierSelectionList, TimeSpan.Zero, lVernierDuration,
                    lVernierMapWidth, lVernierRailTop + 1d, Math.Max(4d, lVernierRailHeight - 2d), lVernierPalette));
                QVernierCollectionSync(lVernierMap.QVernierCoverageList, QVernierNavigator.QVernierCoverageBuild(
                    lVernierMapCoverage, TimeSpan.Zero, lVernierDuration,
                    lVernierMapWidth, lVernierMapBase, QVernierNavigator.QVernierMapBar));

                double lVernierOriginRatio = Math.Clamp(
                    QVernierRatioRead(lVernierOrigin.TotalSeconds, lVernierTotal), 0d, 1d);
                double lVernierEnd = Math.Clamp(
                    QVernierRatioRead(lVernierLimit.TotalSeconds, lVernierTotal), lVernierOriginRatio, 1d);
                double lVernierScopeEdge = lVernierOriginRatio * lVernierMapWidth;
                double lVernierScopeWidth = Math.Max(6d, (lVernierEnd - lVernierOriginRatio) * lVernierMapWidth);
                if (lVernierScopeEdge + lVernierScopeWidth > lVernierMapWidth)
                    lVernierScopeEdge = Math.Max(0d, lVernierMapWidth - lVernierScopeWidth);
                QVernierNavigator.QVernierScopeApply(
                    lVernierMap, lVernierScopeEdge, lVernierScopeWidth, lVernierRailHeight, lVernierMapWidth);
            }
            else
            {
                QVernierMapClear(lVernierMap);
            }
        }
        else
        {
            (lVernierMap.QVernierRailTop, lVernierMap.QVernierRailHeight, lVernierMap.QVernierCoverageTop) =
                (0d, 0d, 0d);
            (lVernierMap.QVernierWavePath, lVernierMap.QVernierWavePresence) = (string.Empty, false);
            QVernierMapClear(lVernierMap);
        }

        double lVernierRulerWidth = lVernierRuler.QVernierWidth;
        double lVernierRulerHeight = lVernierRuler.QVernierHeight;
        if (lVernierRulerWidth > 0d && lVernierRulerHeight > 0d)
        {
            double lVernierTickBand = QVernierNavigator.QVernierLaneHeight;
            double lVernierTrackTop = lVernierTickBand + QVernierNavigator.QVernierRulerGap;
            double lVernierRulerBase = Math.Max(
                0d, Math.Max(0d, lVernierRulerHeight - 1d) - QVernierNavigator.QVernierRulerBar);
            double lVernierTrackHeight = Math.Max(
                0d, lVernierRulerBase - QVernierNavigator.QVernierRulerGap - lVernierTrackTop);
            IReadOnlyList<LSkylinePoint> lVernierWavePoints = lVernierTrackHeight > 0d
                ? lVernierWaveReader(
                    lVernierOrigin, lVernierLimit, lVernierRulerWidth, lVernierTrackTop, lVernierTrackHeight)
                : [];
            lVernierRuler.QVernierTickBand = lVernierTickBand;
            lVernierRuler.QVernierTrackTop = lVernierTrackTop;
            lVernierRuler.QVernierTrackHeight = lVernierTrackHeight;
            lVernierRuler.QVernierCoverageTop = lVernierRulerBase;
            lVernierRuler.QVernierWavePath = lVernierWaveFormatter(lVernierWavePoints);
            lVernierRuler.QVernierWavePresence = lVernierWavePoints.Count > 0;

            TimeSpan lVernierSpan = lVernierLimit - lVernierOrigin;
            if (lVernierDuration > TimeSpan.Zero && lVernierSpan > TimeSpan.Zero && lVernierTrackHeight > 0d)
            {
                QVernierCollectionSync(lVernierRuler.QVernierStrideList, QVernierTickBuild(
                    lVernierOrigin, lVernierLimit, lVernierRulerWidth, lVernierTickBand, lVernierFormatter));
                QVernierCollectionSync(lVernierRuler.QVernierBandList, QVernierBandBuild(
                    lVernierSectionList, lVernierSelectionList, lVernierOrigin, lVernierLimit,
                    lVernierRulerWidth, lVernierTrackTop + 1d, Math.Max(4d, lVernierTrackHeight - 2d),
                    lVernierPalette));
                QVernierCollectionSync(lVernierRuler.QVernierCoverageList, QVernierNavigator.QVernierCoverageBuild(
                    lVernierRulerCoverage, lVernierOrigin, lVernierLimit,
                    lVernierRulerWidth, lVernierRulerBase, QVernierNavigator.QVernierRulerBar));
                QVernierCollectionSync(lVernierRuler.QVernierNotchList, QVernierNotchBuild(
                    lVernierNotchList, lVernierNotchGap, lVernierOrigin, lVernierSpan,
                    lVernierRulerWidth, lVernierTrackTop, lVernierTrackHeight));
            }
            else
            {
                QVernierRulerClear(lVernierRuler);
            }
        }
        else
        {
            (lVernierRuler.QVernierTickBand, lVernierRuler.QVernierTrackTop,
                lVernierRuler.QVernierTrackHeight, lVernierRuler.QVernierCoverageTop) = (0d, 0d, 0d, 0d);
            (lVernierRuler.QVernierWavePath, lVernierRuler.QVernierWavePresence) = (string.Empty, false);
            QVernierRulerClear(lVernierRuler);
        }

        QVernierCursorApply(
            lVernierMap, lVernierRuler, lVernierDuration, lVernierOrigin, lVernierLimit, lVernierCursor,
            lVernierFormatter);
    }

    private static void QVernierNeedleClear(QVernierRulerState lVernierRuler)
    {
        (lVernierRuler.QVernierNeedlePresence, lVernierRuler.QVernierNeedleAbscissa) = (false, 0d);
        (lVernierRuler.QVernierChipCaption, lVernierRuler.QVernierChipEdge, lVernierRuler.QVernierChipTop) =
            (string.Empty, 0d, 0d);
    }

    private static void QVernierMapClear(QVernierMapState lVernierMap)
    {
        QVernierNavigator.QVernierScopeClear(lVernierMap);
        QVernierCollectionSync(lVernierMap.QVernierBandList, []);
        QVernierCollectionSync(lVernierMap.QVernierCoverageList, []);
    }

    private static void QVernierRulerClear(QVernierRulerState lVernierRuler)
    {
        QVernierCollectionSync(lVernierRuler.QVernierStrideList, []);
        QVernierCollectionSync(lVernierRuler.QVernierBandList, []);
        QVernierCollectionSync(lVernierRuler.QVernierCoverageList, []);
        QVernierCollectionSync(lVernierRuler.QVernierNotchList, []);
    }

    private static IReadOnlyList<QVernierBand> QVernierBandBuild(
        IReadOnlyList<LEpisodeSection> lVernierSectionList, IReadOnlyList<ulong> lVernierSelectionList,
        TimeSpan lVernierOrigin, TimeSpan lVernierLimit,
        double lVernierWidth, double lVernierTop, double lVernierHeight, IReadOnlyList<string> lVernierPalette)
    {
        double lVernierSpanSeconds = (lVernierLimit - lVernierOrigin).TotalSeconds;
        if (lVernierSpanSeconds <= 0d || lVernierSectionList.Count == 0)
            return [];

        HashSet<ulong> lVernierSelection = [.. lVernierSelectionList];
        List<QVernierBand> lVernierBandList = [];
        int lVernierIndex = 0;
        foreach (LEpisodeSection lVernierSection in lVernierSectionList)
        {
            string lVernierOrdinal = (++lVernierIndex).ToString(CultureInfo.CurrentCulture);
            TimeSpan lVernierOriginMoment = lVernierSection.LEpisodeOrigin.LHourglassSpan;
            TimeSpan lVernierEnd = lVernierSection.LEpisodeEnd.LHourglassSpan;
            if (lVernierEnd <= lVernierOrigin || lVernierOriginMoment >= lVernierLimit)
                continue;

            double lVernierEdge = Math.Clamp(
                QVernierRatioRead((lVernierOriginMoment - lVernierOrigin).TotalSeconds, lVernierSpanSeconds),
                0d, 1d) * lVernierWidth;
            double lVernierRight = Math.Clamp(
                QVernierRatioRead((lVernierEnd - lVernierOrigin).TotalSeconds, lVernierSpanSeconds),
                0d, 1d) * lVernierWidth;
            double lVernierBandWidth = Math.Max(2d, lVernierRight - lVernierEdge);
            int lVernierBadgeIndex = (int)lVernierSection.LEpisodeColor;
            if (lVernierPalette.Count > 0)
            {
                while (lVernierBadgeIndex >= lVernierPalette.Count) { lVernierBadgeIndex -= lVernierPalette.Count; }
            }
            string lVernierBandColor = lVernierPalette.ElementAtOrDefault(lVernierBadgeIndex) ?? "#FF2C6CCE";
            bool lVernierState = lVernierSelection.Contains(lVernierSection.LEpisodeIdentity);
            double lVernierOpacity =
                lVernierSection.LEpisodeShade == LEpisodeShade.LEpisodeShadeConcealment ? 0.12 : 0.28;
            bool lVernierBadge = lVernierBandWidth >= 22d && lVernierHeight >= 18d;
            lVernierBandList.Add(new QVernierBand(
                lVernierEdge, lVernierTop, lVernierBandWidth, lVernierHeight,
                lVernierBandColor, lVernierOpacity, lVernierState, lVernierOrdinal, lVernierBadge));
        }

        return lVernierBandList;
    }

    private static IReadOnlyList<QVernierStride> QVernierTickBuild(
        TimeSpan lVernierOrigin, TimeSpan lVernierLimit,
        double lVernierWidth, double lVernierTickBand, Func<TimeSpan, string> lVernierFormatter)
    {
        double lVernierSpanSeconds = (lVernierLimit - lVernierOrigin).TotalSeconds;
        double lVernierStride = QVernierIntervalRead(lVernierSpanSeconds, lVernierWidth);
        double lVernierAnchor = Math.Ceiling(QVernierRatioRead(lVernierOrigin.TotalSeconds, lVernierStride))
            * lVernierStride;
        List<QVernierStride> lVernierList = [];
        for (double lVernierMoment = lVernierAnchor; lVernierMoment <= lVernierLimit.TotalSeconds;
             lVernierMoment += lVernierStride)
        {
            double lVernierOffset = QVernierRatioRead(lVernierMoment - lVernierOrigin.TotalSeconds, lVernierSpanSeconds)
                * lVernierWidth;
            if (lVernierOffset < 0d || lVernierOffset > lVernierWidth)
                continue;

            bool lVernierLabelPresence = lVernierOffset + 42d <= lVernierWidth;
            string lVernierCaption = lVernierLabelPresence
                ? lVernierFormatter(TimeSpan.FromSeconds(lVernierMoment))
                : string.Empty;
            lVernierList.Add(new QVernierStride(
                lVernierOffset, lVernierTickBand * 0.5d, lVernierTickBand,
                lVernierCaption, lVernierLabelPresence));
        }

        return lVernierList;
    }

    private static IReadOnlyList<QVernierNotch> QVernierNotchBuild(
        IReadOnlyList<TimeSpan> lVernierNotchList, uint lVernierNotchGap,
        TimeSpan lVernierOrigin, TimeSpan lVernierSpan,
        double lVernierWidth, double lVernierTrackTop, double lVernierTrackHeight)
    {
        double[] lVernierOffsets = lVernierNotchList
            .Select(lVernierNotch => QVernierRatioRead(
                (lVernierNotch - lVernierOrigin).TotalSeconds, lVernierSpan.TotalSeconds))
            .Where(lVernierRatio => lVernierRatio >= 0d && lVernierRatio <= 1d)
            .Select(lVernierRatio => lVernierRatio * lVernierWidth)
            .ToArray();
        if (lVernierOffsets.Length == 0 || !QVernierGapCheck(lVernierOffsets, lVernierNotchGap))
            return [];

        double lVernierLimit = Math.Max(0d, lVernierWidth - 1d);
        List<QVernierNotch> lVernierList = new(lVernierOffsets.Length);
        foreach (double lVernierOffset in lVernierOffsets)
        {
            lVernierList.Add(new QVernierNotch(
                Math.Clamp(lVernierOffset, 0d, lVernierLimit), lVernierTrackTop, lVernierTrackHeight));
        }

        return lVernierList;
    }

    private static double QVernierIntervalRead(double lVernierSpanSeconds, double lVernierWidth)
    {
        double lVernierTarget = Math.Max(1d, lVernierWidth / 90d);
        double lVernierEstimate = QVernierRatioRead(lVernierSpanSeconds, lVernierTarget);
        foreach (double lVernierStride in QVernierTickSteps)
        {
            if (lVernierStride >= lVernierEstimate)
                return lVernierStride;
        }

        return 3600d;
    }

    internal static double QVernierRatioRead(double lVernierPart, double lVernierTotal)
    {
        if (!double.IsFinite(lVernierTotal) || lVernierTotal <= 0d)
            return 0d;
        return lVernierPart * Math.Pow(lVernierTotal, -1);
    }

    private static bool QVernierGapCheck(double[] lVernierOffsetList, uint lVernierGap)
    {
        double lVernierMinimum = Math.Max(1d, lVernierGap);
        double? lVernierAnchor = null;
        foreach (double lVernierOffset in lVernierOffsetList)
        {
            if (lVernierAnchor is { } lVernierEdge && lVernierOffset - lVernierEdge < lVernierMinimum)
                return false;
            lVernierAnchor = lVernierOffset;
        }

        return true;
    }

    internal static QVernierCaption QVernierCaptionBuild(Func<string, string> lVernierPhrase) =>
        new(
            lVernierPhrase("Flow.Text.Position"), lVernierPhrase("Flow.Band.SeekSource"),
            lVernierPhrase("Compass.ZoomIn.Label"), lVernierPhrase("Compass.ZoomIn.Tooltip"),
            lVernierPhrase("Compass.ZoomOut.Label"), lVernierPhrase("Compass.ZoomOut.Tooltip"));

    internal static void QVernierCollectionSync<Item>(
        ObservableCollection<Item> lVernierTarget, IReadOnlyList<Item> lVernierSource)
    {
        if (lVernierTarget.SequenceEqual(lVernierSource)) { return; }
        lVernierTarget.Clear();
        foreach (Item lVernierItem in lVernierSource) { lVernierTarget.Add(lVernierItem); }
    }
}
