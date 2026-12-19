using Cadroue.Capsule;

namespace Cadroue.Deportment;

internal sealed class QGantryDrag
{
    private QGantryTab? _qGantryDragTab;
    private double _qGantryOriginAbscissa;
    private double _qGantryOriginOrdinate;
    private double _qGantryGrabAbscissa;
    private double _qGantryGrabOrdinate;
    private double _qGantryWidth;
    private double _qGantryHeight;
    private bool _qGantryActiveFlag;
    private Action? _qGantryReleaseAction;

    internal bool QGantryDragState => _qGantryDragTab is not null && !_qGantryActiveFlag;
    internal bool QGantryActiveState => _qGantryActiveFlag;

    internal bool QGantryDragCheck(
        double qGantryAbscissa, double qGantryOrdinate, LRiggingReach qGantryReach) =>
        Math.Abs(qGantryAbscissa - _qGantryOriginAbscissa) >= qGantryReach.LRiggingReachWidth
        || Math.Abs(qGantryOrdinate - _qGantryOriginOrdinate) >= qGantryReach.LRiggingReachHeight;

    internal void QGantryDragStart(
        QGantryTab qGantryTab,
        double qGantryOriginAbscissa,
        double qGantryOriginOrdinate,
        double qGantryGrabAbscissa,
        double qGantryGrabOrdinate,
        double qGantryWidth,
        double qGantryHeight,
        Func<bool> qGantryCaptureAction,
        Action qGantryReleaseAction)
    {
        _ = QGantryDragClear();
        if (!qGantryCaptureAction()) { return; }

        _qGantryDragTab = qGantryTab;
        _qGantryOriginAbscissa = qGantryOriginAbscissa;
        _qGantryOriginOrdinate = qGantryOriginOrdinate;
        _qGantryGrabAbscissa = qGantryGrabAbscissa;
        _qGantryGrabOrdinate = qGantryGrabOrdinate;
        _qGantryWidth = qGantryWidth;
        _qGantryHeight = qGantryHeight;
        _qGantryActiveFlag = false;
        _qGantryReleaseAction = qGantryReleaseAction;
    }

    internal void QGantryDragMove(
        double qGantryHostAbscissa,
        double qGantryHostOrdinate,
        bool qGantryPressFlag,
        bool qGantryPastFlag,
        Action<QGantryTab, double, double, double, double> qGantryShowAction,
        Action<double, double> qGantryPlaceAction,
        Action qGantryCancelAction)
    {
        if (_qGantryDragTab is not { } qGantryTab) { return; }
        if (!qGantryPressFlag) { qGantryCancelAction(); return; }

        double qGantryAbscissa = qGantryHostAbscissa - _qGantryGrabAbscissa;
        double qGantryOrdinate = qGantryHostOrdinate - _qGantryGrabOrdinate;
        if (!_qGantryActiveFlag)
        {
            if (!qGantryPastFlag) { return; }
            _qGantryActiveFlag = true;
            qGantryShowAction(qGantryTab, qGantryAbscissa, qGantryOrdinate, _qGantryWidth, _qGantryHeight);
            return;
        }

        qGantryPlaceAction(qGantryAbscissa, qGantryOrdinate);
    }

    internal (QGantryTab? QGantryDragTab, int QGantryTargetIndex) QGantryDragRelease(
        double qGantryPanelAbscissa,
        double qGantryPanelOrdinate,
        (double qGantryAbscissa, double qGantryOrdinate)?[] qGantryEdgeList,
        bool qGantryRail)
    {
        QGantryTab? qGantryTab = _qGantryActiveFlag ? _qGantryDragTab : null;
        _ = QGantryDragClear();
        if (qGantryTab is null) { return (null, -1); }

        double qGantryPointer = qGantryRail ? qGantryPanelAbscissa : qGantryPanelOrdinate;
        return (qGantryTab, QGantryTargetResolve(qGantryPointer, qGantryEdgeList, qGantryRail));
    }

    internal bool QGantryDragClear()
    {
        bool qGantryActiveFlag = _qGantryActiveFlag;
        Action? qGantryReleaseAction = _qGantryReleaseAction;
        (_qGantryDragTab, _qGantryActiveFlag, _qGantryReleaseAction) = (null, false, null);
        qGantryReleaseAction?.Invoke();
        return qGantryActiveFlag;
    }

    private static int QGantryTargetResolve(
        double qGantryPointer, (double qGantryAbscissa, double qGantryOrdinate)?[] qGantryEdgeList,
        bool qGantryRail)
    {
        int qGantryIndex = 0;
        double qGantryBoundary = 0;
        foreach (var qGantryEdge in qGantryEdgeList)
        {
            if ((qGantryRail ? qGantryEdge?.qGantryAbscissa : qGantryEdge?.qGantryOrdinate)
                is not { } qGantryLimit || qGantryLimit <= qGantryBoundary) { return -1; }
            if (qGantryPointer < qGantryLimit) { return qGantryIndex; }
            qGantryBoundary = qGantryLimit;
            ++qGantryIndex;
        }

        return qGantryEdgeList.Length - 1;
    }
}
