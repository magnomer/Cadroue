using System.Collections.ObjectModel;
using Cadroue.Capsule;

namespace Cadroue.Deportment;

internal sealed class QPresetDrag
{
    private QPresetRow? _qPresetDragRow;
    private double _qPresetOriginAbscissa;
    private double _qPresetOriginOrdinate;
    private bool _qPresetActiveFlag;
    private Action? _qPresetReleaseAction;

    internal QPresetRow? QPresetDragRow => _qPresetDragRow;
    internal bool QPresetDragState => _qPresetActiveFlag;

    internal bool QPresetDragCheck(
        double qPresetAbscissa, double qPresetOrdinate, LRiggingReach qPresetReach) =>
        Math.Abs(qPresetAbscissa - _qPresetOriginAbscissa) >= qPresetReach.LRiggingReachWidth
        || Math.Abs(qPresetOrdinate - _qPresetOriginOrdinate) >= qPresetReach.LRiggingReachHeight;

    internal void QPresetDragStart(
        QPresetRow qPresetRow,
        double qPresetOriginAbscissa,
        double qPresetOriginOrdinate,
        Func<bool> qPresetCaptureAction,
        Action qPresetReleaseAction)
    {
        _ = QPresetDragClear();
        if (!qPresetCaptureAction()) { return; }

        _qPresetDragRow = qPresetRow;
        _qPresetOriginAbscissa = qPresetOriginAbscissa;
        _qPresetOriginOrdinate = qPresetOriginOrdinate;
        _qPresetActiveFlag = false;
        _qPresetReleaseAction = qPresetReleaseAction;
    }

    internal void QPresetDragMove(
        double qPresetOrdinate,
        double qPresetHeight,
        bool qPresetPressFlag,
        bool qPresetPastFlag,
        ObservableCollection<QPresetEntry> qPresetEntryList)
    {
        if (_qPresetDragRow is not { } qPresetRow) { return; }
        if (!qPresetPressFlag) { QPresetDragCancel(qPresetEntryList); return; }
        if (!_qPresetActiveFlag)
        {
            if (!qPresetPastFlag) { return; }
            if (!qPresetRow.QPresetRowPlacement) { QPresetDragCancel(qPresetEntryList); return; }
            _qPresetActiveFlag = true;
        }

        int qPresetSourceIndex = qPresetEntryList.IndexOf(qPresetRow);
        if (qPresetSourceIndex < 0) { QPresetDragCancel(qPresetEntryList); return; }
        int qPresetSlot = QPresetSlotResolve(
            qPresetOrdinate, qPresetHeight, qPresetEntryList.Count, qPresetSourceIndex);
        if (qPresetSlot >= 0) { QPresetPanel.QPresetTargetShow(qPresetEntryList, qPresetSourceIndex, qPresetSlot); }
    }

    internal (QPresetRow? QPresetDragRow, int QPresetSourceIndex, int QPresetSlot, bool QPresetDragState)
        QPresetDragRelease(
            double qPresetOrdinate, double qPresetHeight, ObservableCollection<QPresetEntry> qPresetEntryList)
    {
        (QPresetRow? qPresetRow, bool qPresetActiveFlag) = QPresetDragClear();
        QPresetPanel.QPresetTargetClear(qPresetEntryList);
        if (qPresetRow is null || !qPresetActiveFlag) { return (qPresetRow, -1, -1, false); }

        int qPresetSourceIndex = qPresetEntryList.IndexOf(qPresetRow);
        int qPresetSlot = QPresetSlotResolve(
            qPresetOrdinate, qPresetHeight, qPresetEntryList.Count, qPresetSourceIndex);
        return (qPresetRow, qPresetSourceIndex, qPresetSlot, true);
    }

    internal void QPresetDragCancel(ObservableCollection<QPresetEntry> qPresetEntryList)
    {
        _ = QPresetDragClear();
        QPresetPanel.QPresetTargetClear(qPresetEntryList);
    }

    private (QPresetRow? QPresetDragRow, bool QPresetDragState) QPresetDragClear()
    {
        QPresetRow? qPresetRow = _qPresetDragRow;
        bool qPresetActiveFlag = _qPresetActiveFlag;
        Action? qPresetReleaseAction = _qPresetReleaseAction;
        (_qPresetDragRow, _qPresetActiveFlag, _qPresetReleaseAction) = (null, false, null);
        qPresetReleaseAction?.Invoke();
        return (qPresetRow, qPresetActiveFlag);
    }

    private static int QPresetSlotResolve(
        double qPresetOrdinate, double qPresetHeight, int qPresetCount, int qPresetSourceIndex)
    {
        if (qPresetCount <= 0 || qPresetHeight <= 0 || qPresetSourceIndex < 0) { return -1; }

        int qPresetSlot = 0;
        double qPresetScale = 2 * qPresetCount * qPresetOrdinate;
        for (int qPresetIndex = 0; qPresetIndex < qPresetCount; qPresetIndex++)
        {
            if (qPresetIndex == qPresetSourceIndex) { continue; }
            if (((2 * qPresetIndex) + 1) * qPresetHeight < qPresetScale) { qPresetSlot++; }
        }

        return qPresetSlot;
    }
}
