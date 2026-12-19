using Cadroue.Capsule;

namespace Cadroue.Deportment;

internal sealed class QWeirDrag
{
    private QWeirRule? _qWeirPressTarget;
    private QWeirRule? _qWeirDragRule;
    private double _qWeirOriginAbscissa;
    private double _qWeirOriginOrdinate;
    private double _qWeirDragAbscissa;
    private double _qWeirDragOrdinate;
    private bool _qWeirDragState;

    internal QWeirRule? QWeirDragRule => _qWeirDragRule;
    internal bool QWeirDragState => _qWeirDragState;
    internal double QWeirDragAbscissa => _qWeirDragAbscissa;
    internal double QWeirDragOrdinate => _qWeirDragOrdinate;

    internal void QWeirDragPrepare(
        QWeirRule qWeirRule,
        double qWeirOffsetAbscissa,
        double qWeirOffsetOrdinate)
    {
        _qWeirPressTarget = qWeirRule;
        _qWeirDragAbscissa = qWeirOffsetAbscissa;
        _qWeirDragOrdinate = qWeirOffsetOrdinate;
    }

    internal bool QWeirDragStart(double qWeirAbscissa, double qWeirOrdinate)
    {
        QWeirRule? qWeirRule = _qWeirPressTarget;
        _qWeirPressTarget = null;
        if (qWeirRule is null) { return false; }
        _qWeirDragRule = qWeirRule;
        _qWeirOriginAbscissa = qWeirAbscissa;
        _qWeirOriginOrdinate = qWeirOrdinate;
        _qWeirDragState = false;
        return true;
    }

    internal bool QWeirDragCheck(bool qWeirPressState) => _qWeirDragRule is not null && qWeirPressState;

    internal bool QWeirDragResolve(double qWeirAbscissa, double qWeirOrdinate, LRiggingReach qWeirReach)
    {
        if (_qWeirDragRule is null || _qWeirDragState) { return false; }
        if (Math.Abs(qWeirAbscissa - _qWeirOriginAbscissa) < qWeirReach.LRiggingReachWidth
            && Math.Abs(qWeirOrdinate - _qWeirOriginOrdinate) < qWeirReach.LRiggingReachHeight)
        { return false; }
        _qWeirDragState = true;
        return true;
    }

    internal bool QWeirDragRelease() => _qWeirDragRule is not null;

    internal void QWeirDragClear()
    {
        _qWeirPressTarget = null;
        _qWeirDragRule = null;
        _qWeirDragState = false;
    }

    internal static double QWeirCenterRead(double qWeirTop, double qWeirHeight) => qWeirTop + qWeirHeight / 2;

    internal static int QWeirIndexRead(double qWeirPointer, IReadOnlyList<double> qWeirCenters)
    {
        int qWeirTarget = 0;
        int qWeirIndex = 0;
        foreach (double qWeirCenter in qWeirCenters)
        {
            if (qWeirPointer > qWeirCenter) { qWeirTarget = qWeirIndex + 1; }
            qWeirIndex++;
        }
        return Math.Clamp(qWeirTarget, 0, qWeirCenters.Count);
    }
}
