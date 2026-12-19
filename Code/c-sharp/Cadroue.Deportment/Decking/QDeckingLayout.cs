using System.Globalization;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal enum QDeckingUnit { QDeckingUnitStar, QDeckingUnitPixel, QDeckingUnitAuto }

internal sealed class QDeckingLayout
{
    private const int QDeckingColumnCount = 11;
    private const double QDeckingGutterWidth = 6, QDeckingGroupMinimum = 260;
    private const double QDeckingFileMinimum = 300, QDeckingSectionMinimum = 300, QDeckingStageMinimum = 184,
        QDeckingMiddleMinimum = 360, QDeckingFixMinimum = 300, QDeckingChannelMinimum = 300,
        QDeckingViewerMinimum = 320, QDeckingExportMinimum = 300;

    private readonly QDeckingColumn[] _qDeckingColumnList =
    [
        new(1, QDeckingUnit.QDeckingUnitStar, QDeckingFileMinimum),
        new(QDeckingGutterWidth, QDeckingUnit.QDeckingUnitPixel, QDeckingGutterWidth),
        new(1, QDeckingUnit.QDeckingUnitStar, QDeckingSectionMinimum),
        new(QDeckingGutterWidth, QDeckingUnit.QDeckingUnitPixel, QDeckingGutterWidth),
        new(1, QDeckingUnit.QDeckingUnitStar, QDeckingStageMinimum),
        new(QDeckingGutterWidth, QDeckingUnit.QDeckingUnitPixel, QDeckingGutterWidth),
        new(1, QDeckingUnit.QDeckingUnitStar, QDeckingMiddleMinimum),
        new(QDeckingGutterWidth, QDeckingUnit.QDeckingUnitPixel, QDeckingGutterWidth),
        new(1, QDeckingUnit.QDeckingUnitStar, QDeckingViewerMinimum),
        new(QDeckingGutterWidth, QDeckingUnit.QDeckingUnitPixel, QDeckingGutterWidth),
        new(1, QDeckingUnit.QDeckingUnitStar, QDeckingExportMinimum),
    ];

    private readonly Dictionary<Guid, LDioramaLayout> _qDeckingTable = [];
    private Guid _qDeckingIdentity;
    private int[] _qDeckingOrder = [];
    private bool _qDeckingBatchFlag, _qDeckingWidthFlag;
    private nuint[] _qDeckingDefaultFold = [];
    internal bool QDeckingExportFold { get; private set; }
    private Func<double[]>? _qDeckingWidthReader;

    internal QDeckingLayout() => QDeckingColumnSync();

    internal IReadOnlyList<QDeckingColumn> QDeckingColumnList => _qDeckingColumnList;
    internal bool QDeckingSectionState { get; private set; } = true;
    internal bool QDeckingGroupState { get; private set; }
    internal bool QDeckingStageState { get; private set; } = true;
    internal bool QDeckingFixState { get; private set; }
    internal bool QDeckingInspectorState { get; private set; }
    internal bool QDeckingDetectorState { get; private set; } = true;
    internal bool QDeckingChannelState { get; private set; }
    internal bool QDeckingFileGutter { get; private set; } = true;
    internal bool QDeckingSectionGutter { get; private set; } = true;
    internal bool QDeckingStageGutter { get; private set; } = true;
    internal bool QDeckingMiddleGutter { get; private set; } = true;
    internal bool QDeckingViewerGutter { get; private set; } = true;

    internal void QDeckingGridAttach(Func<double[]> qDeckingWidthReader)
    { _qDeckingWidthReader = qDeckingWidthReader; QDeckingLayoutSync(); }

    internal void QDeckingGridDetach() => _qDeckingWidthReader = null;

    internal LDioramaLayout[] QDeckingLayoutRead() => [.. _qDeckingTable.Values];

    internal void QDeckingLayoutApply(LDioramaLayout[] qDeckingList)
    {
        _qDeckingIdentity = Guid.Empty;
        _qDeckingTable.Clear();
        foreach (var qDeckingLayout in qDeckingList)
            _qDeckingTable.TryAdd(qDeckingLayout.LDioramaIdentity, qDeckingLayout);
    }

    internal bool QDeckingLayoutSelect(LQuireTitle[] qDeckingList, Guid qDeckingIdentity, LQuireKind? qDeckingKind)
    {
        foreach (var qDeckingTab in _qDeckingTable.Keys.Except(
            qDeckingList.Select(qDeckingTitle => qDeckingTitle.LQuireIdentity)).ToArray())
            _qDeckingTable.Remove(qDeckingTab);
        if (_qDeckingIdentity == qDeckingIdentity) return false;
        _qDeckingIdentity = qDeckingIdentity;
        _qDeckingBatchFlag = qDeckingKind == LQuireKind.LQuireKindBatch;
        if (qDeckingKind is null || _qDeckingBatchFlag) return true;

        QDeckingSectionState = QDeckingDetectorState = qDeckingKind == LQuireKind.LQuireKindDivision;
        QDeckingGroupState = qDeckingKind == LQuireKind.LQuireKindMerger;
        QDeckingInspectorState = qDeckingKind is LQuireKind.LQuireKindEdit or LQuireKind.LQuireKindAudio;
        QDeckingStageState = QDeckingSectionState || QDeckingInspectorState;
        QDeckingChannelState = qDeckingKind == LQuireKind.LQuireKindChannel;
        QDeckingFixState = qDeckingKind == LQuireKind.LQuireKindFix;
        _qDeckingOrder = qDeckingKind switch
        {
            LQuireKind.LQuireKindDivision => [0, 2, 4, 6, 8, 10],
            LQuireKind.LQuireKindMerger => [0, 2, 8, 10],
            LQuireKind.LQuireKindFix => [0, 6, 8, 10],
            LQuireKind.LQuireKindEdit or LQuireKind.LQuireKindAudio => [0, 4, 6, 8, 10],
            LQuireKind.LQuireKindChannel => [0, 6, 8],
            _ => [0, 8, 10]
        };
        _qDeckingTable.TryGetValue(qDeckingIdentity, out var qDeckingLayout);
        var qDeckingWidthList = qDeckingLayout.LDioramaPanelWidth ?? [];
        bool qDeckingWidthState = qDeckingWidthList.Length == _qDeckingOrder.Length
            && qDeckingWidthList.All(qDeckingValue => qDeckingValue > 0) && double.IsFinite(qDeckingWidthList.Sum());
        _qDeckingWidthFlag = qDeckingWidthState && qDeckingWidthList.Distinct().Skip(1).Any();
        QDeckingExportFold = !QDeckingChannelState && !QDeckingGroupState && qDeckingLayout.LDioramaExportHiding;
        nuint[] qDeckingFoldList = qDeckingLayout.LDioramaPanelFold ?? [];
        _qDeckingDefaultFold = qDeckingKind switch
        {
            LQuireKind.LQuireKindDivision => [2, 3],
            LQuireKind.LQuireKindEdit => [2],
            LQuireKind.LQuireKindFix => [1],
            _ => []
        };
        if (!qDeckingWidthState && qDeckingFoldList.Length == 0 && !QDeckingExportFold)
            qDeckingFoldList = _qDeckingDefaultFold;
        for (int qDeckingIndex = 0; qDeckingIndex < QDeckingColumnCount; qDeckingIndex += 2)
        {
            int qDeckingSlot = Array.IndexOf(_qDeckingOrder, qDeckingIndex);
            if (qDeckingSlot < 0)
            {
                QDeckingColumnSet(qDeckingIndex, 0, QDeckingUnit.QDeckingUnitPixel, 0);
                continue;
            }
            if (_qDeckingColumnList.ElementAtOrDefault(qDeckingIndex) is not { } qDeckingColumn) continue;
            qDeckingColumn.QDeckingColumnWeight = _qDeckingWidthFlag
                ? qDeckingWidthList.ElementAtOrDefault(qDeckingSlot) : 1;
            QDeckingColumnApply(qDeckingIndex, qDeckingIndex == 10 ? QDeckingExportFold
                : qDeckingIndex < 8 && !(QDeckingChannelState && qDeckingIndex == 6)
                    && qDeckingFoldList.Contains(nuint.CreateChecked(qDeckingSlot)));
        }
        QDeckingLayoutSync();
        return true;
    }

    internal double[] QDeckingWeightRead() =>
        _qDeckingTable.GetValueOrDefault(_qDeckingIdentity).LDioramaPanelWidth ?? [];

    internal bool QDeckingBatchSet(double[] qDeckingWidthList)
    {
        if (!_qDeckingBatchFlag || _qDeckingIdentity == Guid.Empty) return false;
        QDeckingLayoutSave(new(_qDeckingIdentity, qDeckingWidthList, false, []));
        return true;
    }

    internal bool QDeckingPaneSet(int qDeckingIndex, bool qDeckingCollapse)
    {
        if (_qDeckingIdentity == Guid.Empty || _qDeckingBatchFlag || !_qDeckingOrder.Contains(qDeckingIndex)
            || (qDeckingIndex == 10 ? QDeckingExportFold : QDeckingCollapsedCheck(qDeckingIndex)) == qDeckingCollapse)
            return false;
        if (qDeckingIndex == 10) QDeckingExportFold = qDeckingCollapse;
        QDeckingColumnApply(qDeckingIndex, qDeckingCollapse);
        QDeckingLayoutSync();
        QDeckingLayoutSave();
        return true;
    }

    private void QDeckingLayoutSave(LDioramaLayout qDeckingLayout)
    {
        _qDeckingTable.Remove(_qDeckingIdentity);
        _qDeckingTable.TryAdd(_qDeckingIdentity, qDeckingLayout);
    }

    private double QDeckingWeightRead(int qDeckingIndex) =>
        _qDeckingColumnList.ElementAtOrDefault(qDeckingIndex)?.QDeckingColumnWeight ?? 0;

    private void QDeckingLayoutSave()
    {
        nuint[] qDeckingFoldList = _qDeckingOrder.Where(QDeckingCollapsedCheck)
            .Select(qDeckingIndex => nuint.CreateChecked(Array.IndexOf(_qDeckingOrder, qDeckingIndex))).ToArray();
        double[] qDeckingWeightList = _qDeckingOrder.Select(QDeckingWeightRead).ToArray();
        bool qDeckingCustomWidth = _qDeckingWidthFlag && qDeckingWeightList.Distinct().Skip(1).Any();
        if (!qDeckingCustomWidth && !QDeckingExportFold && qDeckingFoldList.SequenceEqual(_qDeckingDefaultFold))
        {
            QDeckingLayoutSave(new(_qDeckingIdentity, [], false, []));
            return;
        }
        double[] qDeckingWidthList = qDeckingCustomWidth
            || (_qDeckingDefaultFold.Length > 0 && qDeckingFoldList.Length == 0 && !QDeckingExportFold)
            ? qDeckingWeightList : [];
        QDeckingLayoutSave(new(_qDeckingIdentity, qDeckingWidthList, QDeckingExportFold, qDeckingFoldList));
    }

    private void QDeckingColumnApply(int qDeckingIndex, bool qDeckingCollapse)
    {
        double qDeckingMinimum = qDeckingIndex switch
        {
            0 => QDeckingFileMinimum,
            2 => QDeckingGroupState ? QDeckingGroupMinimum : QDeckingSectionMinimum,
            4 => QDeckingStageMinimum,
            6 => QDeckingFixState ? QDeckingFixMinimum : QDeckingChannelState
                ? QDeckingChannelMinimum : QDeckingMiddleMinimum,
            8 => QDeckingViewerMinimum,
            _ => QDeckingExportMinimum
        };
        if (qDeckingCollapse)
            QDeckingColumnSet(qDeckingIndex, 0,
                qDeckingIndex == 10 ? QDeckingUnit.QDeckingUnitPixel : QDeckingUnit.QDeckingUnitAuto, 0);
        else if (qDeckingIndex == 0 && QDeckingChannelState && !_qDeckingWidthFlag)
            QDeckingColumnSet(0, QDeckingFileMinimum, QDeckingUnit.QDeckingUnitPixel, QDeckingFileMinimum);
        else QDeckingColumnSet(qDeckingIndex, QDeckingWeightRead(qDeckingIndex),
            QDeckingUnit.QDeckingUnitStar, qDeckingMinimum);
    }

    internal bool QDeckingColumnMove(int qDeckingGutter, double qDeckingDelta)
    {
        if (_qDeckingBatchFlag || _qDeckingIdentity == Guid.Empty || Math.Abs(qDeckingDelta) <= 0
            || qDeckingGutter <= 0
            || qDeckingGutter >= QDeckingColumnCount - 1
            || _qDeckingWidthReader?.Invoke() is not { Length: QDeckingColumnCount } qDeckingWidths)
        { return false; }

        int qDeckingLeftIndex = qDeckingGutter - 1;
        int qDeckingRightIndex = QDeckingNextFind(qDeckingGutter + 1);
        if (qDeckingRightIndex < 0
            || QDeckingHiddenCheck(qDeckingLeftIndex)
            || QDeckingCollapsedCheck(qDeckingLeftIndex)
            || QDeckingCollapsedCheck(qDeckingRightIndex)
            || _qDeckingColumnList.ElementAtOrDefault(qDeckingLeftIndex) is not { } qDeckingLeftColumn
            || _qDeckingColumnList.ElementAtOrDefault(qDeckingRightIndex) is not { } qDeckingRightColumn)
        { return false; }

        double qDeckingLeftWidth = qDeckingWidths.ElementAtOrDefault(qDeckingLeftIndex);
        double qDeckingRightWidth = qDeckingWidths.ElementAtOrDefault(qDeckingRightIndex);
        double qDeckingLeftMinimum = qDeckingLeftColumn.QDeckingColumnMinimum;
        double qDeckingRightMinimum = qDeckingRightColumn.QDeckingColumnMinimum;
        if (qDeckingLeftWidth <= 0 || qDeckingRightWidth <= 0) { return false; }

        qDeckingDelta = Math.Max(qDeckingDelta, Math.Min(0, qDeckingLeftMinimum - qDeckingLeftWidth));
        double qDeckingShift = Math.Min(qDeckingDelta, Math.Max(0, qDeckingRightWidth - qDeckingRightMinimum));
        double qDeckingOverflow = qDeckingDelta - qDeckingShift;
        if (qDeckingDelta == 0) return false;
        var qDeckingList = _qDeckingOrder.Where(qDeckingIndex =>
            !QDeckingHiddenCheck(qDeckingIndex) && !QDeckingCollapsedCheck(qDeckingIndex)).ToArray();
        double qDeckingTotal = qDeckingList.Sum(qDeckingIndex => qDeckingWidths.ElementAtOrDefault(qDeckingIndex));
        qDeckingTotal += qDeckingOverflow;
        double qDeckingScale = (double)qDeckingList.Sum(QDeckingWeightRead) / qDeckingTotal;
        _qDeckingWidthFlag = true;
        foreach (int qDeckingIndex in qDeckingList)
        {
            if (_qDeckingColumnList.ElementAtOrDefault(qDeckingIndex) is not { } qDeckingColumn) continue;
            double qDeckingSize = qDeckingWidths.ElementAtOrDefault(qDeckingIndex);
            if (qDeckingIndex == qDeckingLeftIndex) qDeckingSize += qDeckingDelta;
            if (qDeckingIndex == qDeckingRightIndex) qDeckingSize -= qDeckingShift;
            qDeckingColumn.QDeckingColumnWeight = qDeckingSize * qDeckingScale;
            bool qDeckingPixelFlag = (qDeckingIndex == qDeckingLeftIndex && qDeckingOverflow > 0)
                || (qDeckingColumn.QDeckingColumnUnit == QDeckingUnit.QDeckingUnitPixel
                    && qDeckingColumn.QDeckingColumnValue > qDeckingColumn.QDeckingColumnMinimum);
            if (qDeckingPixelFlag && qDeckingSize > qDeckingColumn.QDeckingColumnMinimum)
                QDeckingColumnSet(
                    qDeckingIndex, qDeckingSize, QDeckingUnit.QDeckingUnitPixel, qDeckingColumn.QDeckingColumnMinimum);
            else QDeckingColumnApply(qDeckingIndex, false);
        }
        QDeckingLayoutSave();
        QDeckingColumnSync();
        return true;
    }

    internal double? QDeckingScrollRead(double qDeckingHostWidth)
    {
        if (qDeckingHostWidth <= 0
            || _qDeckingWidthReader?.Invoke() is not { Length: QDeckingColumnCount } qDeckingWidths)
        { return null; }

        double qDeckingTotal = 0;
        for (int qDeckingIndex = 0; qDeckingIndex < QDeckingColumnCount; qDeckingIndex++)
        {
            if (_qDeckingColumnList.ElementAtOrDefault(qDeckingIndex) is not { } qDeckingColumn) { continue; }
            qDeckingTotal += qDeckingColumn.QDeckingColumnUnit switch
            {
                QDeckingUnit.QDeckingUnitPixel =>
                    Math.Max(qDeckingColumn.QDeckingColumnMinimum, qDeckingColumn.QDeckingColumnValue),
                QDeckingUnit.QDeckingUnitStar => qDeckingColumn.QDeckingColumnMinimum,
                _ => Math.Max(qDeckingColumn.QDeckingColumnMinimum, qDeckingWidths.ElementAtOrDefault(qDeckingIndex)),
            };
        }

        return Math.Max(qDeckingHostWidth, qDeckingTotal);
    }

    private void QDeckingColumnSet(
        int qDeckingIndex, double qDeckingValue, QDeckingUnit qDeckingUnit, double qDeckingMinimum)
    {
        if (_qDeckingColumnList.ElementAtOrDefault(qDeckingIndex) is not { } qDeckingColumn) { return; }
        qDeckingColumn.QDeckingColumnValue = qDeckingValue;
        qDeckingColumn.QDeckingColumnUnit = qDeckingUnit;
        qDeckingColumn.QDeckingColumnMinimum = qDeckingMinimum;
    }

    private void QDeckingLayoutSync() { QDeckingGutterSync(); QDeckingColumnSync(); }

    private void QDeckingGutterSync()
    {
        for (int qDeckingGutter = 1; qDeckingGutter < QDeckingColumnCount; qDeckingGutter += 2)
        {
            int qDeckingLeftIndex = qDeckingGutter - 1;
            int qDeckingNextIndex = QDeckingNextFind(qDeckingGutter + 1);
            bool qDeckingActiveFlag = !QDeckingHiddenCheck(qDeckingLeftIndex)
                && !QDeckingCollapsedCheck(qDeckingLeftIndex)
                && qDeckingNextIndex >= 0
                && !QDeckingCollapsedCheck(qDeckingNextIndex);
            double qDeckingSize = qDeckingActiveFlag ? QDeckingGutterWidth : 0;
            QDeckingColumnSet(qDeckingGutter, qDeckingSize, QDeckingUnit.QDeckingUnitPixel, qDeckingSize);
            switch (qDeckingGutter)
            {
                case 1: QDeckingFileGutter = qDeckingActiveFlag; break;
                case 3: QDeckingSectionGutter = qDeckingActiveFlag; break;
                case 5: QDeckingStageGutter = qDeckingActiveFlag; break;
                case 7: QDeckingMiddleGutter = qDeckingActiveFlag; break;
                case 9: QDeckingViewerGutter = qDeckingActiveFlag; break;
            }
        }
    }

    private void QDeckingColumnSync()
    {
        foreach (QDeckingColumn qDeckingColumn in _qDeckingColumnList)
        {
            if (qDeckingColumn.QDeckingColumnUnit == QDeckingUnit.QDeckingUnitAuto)
            {
                qDeckingColumn.QDeckingColumnMinimum = 0;
                qDeckingColumn.QDeckingColumnWidth = "Auto";
                continue;
            }

            string qDeckingWording = qDeckingColumn.QDeckingColumnValue.ToString("R", CultureInfo.InvariantCulture);
            qDeckingColumn.QDeckingColumnWidth = qDeckingColumn.QDeckingColumnUnit == QDeckingUnit.QDeckingUnitStar
                ? qDeckingWording + "*"
                : qDeckingWording;
        }
    }

    private int QDeckingNextFind(int qDeckingIndex)
    {
        for (int qDeckingNextIndex = qDeckingIndex; qDeckingNextIndex < QDeckingColumnCount; qDeckingNextIndex += 2)
        {
            if (!QDeckingHiddenCheck(qDeckingNextIndex)) { return qDeckingNextIndex; }
        }
        return -1;
    }

    private bool QDeckingHiddenCheck(int qDeckingIndex)
    {
        if (_qDeckingColumnList.ElementAtOrDefault(qDeckingIndex) is not { } qDeckingColumn) { return true; }
        if (qDeckingColumn.QDeckingColumnUnit == QDeckingUnit.QDeckingUnitPixel
            && qDeckingColumn.QDeckingColumnValue == 0
            && qDeckingColumn.QDeckingColumnMinimum == 0)
        { return true; }
        return qDeckingIndex switch
        {
            2 => !QDeckingSectionState && !QDeckingGroupState,
            4 => !QDeckingStageState,
            6 => !QDeckingInspectorState && !QDeckingFixState && !QDeckingDetectorState && !QDeckingChannelState,
            _ => false,
        };
    }

    internal bool QDeckingCollapsedCheck(int qDeckingIndex) =>
        _qDeckingColumnList.ElementAtOrDefault(qDeckingIndex)?.QDeckingColumnUnit == QDeckingUnit.QDeckingUnitAuto;
}
