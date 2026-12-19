using System.Globalization;
using System.Text;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QMonocleSurface
{
    private const double QMonocleSurfaceSide = 150.0;
    private const double QMonocleSurfaceScale = 1.0 / QMonocleSurfaceSide;
    private const double QMonocleRadius = 5.0;

    private IReadOnlyList<LRegimenPointView> _qMonoclePointList = [];
    private Guid? _qMonocleSelection;
    private Guid? _qMonocleDrag;
    private (double, double)? _qMonocleMotion;
    private bool _qMonocleAccess;
    private bool _qMonocleCaptureFlag;

    internal void QMonocleSurfaceDraw(
        QMonocleCurveState lMonocleState,
        bool lMonocleAccess,
        IReadOnlyList<LRegimenPointView> lMonoclePointList,
        Guid? lMonocleSelection,
        (double, double)[] lMonocleHistogram)
    {
        _qMonocleAccess = lMonocleAccess;
        _qMonoclePointList = lMonoclePointList;
        _qMonocleSelection = lMonocleSelection;
        if (!_qMonocleAccess)
        {
            _qMonocleDrag = null;
            _qMonocleMotion = null;
            _qMonocleCaptureFlag = false;
        }

        lMonocleState.QMonocleHistogramPath = lMonocleHistogram.Length >= 3
            ? QMonoclePathFormat(lMonocleHistogram)
            : string.Empty;
        QMonocleSurfaceSync(lMonocleState);
    }

    internal void QMonocleSurfaceSelect(
        QMonocleCurveState lMonocleState, Guid lMonoclePoint, bool lMonocleSyncFlag = true)
    {
        _qMonocleSelection = lMonoclePoint;
        if (_qMonocleCaptureFlag) { _qMonocleDrag = lMonoclePoint; }
        if (lMonocleSyncFlag) { QMonocleSurfaceSync(lMonocleState); }
    }

    internal bool QMonocleDragStart(
        QMonocleCurveState lMonocleState,
        double lMonocleAbscissa,
        double lMonocleOrdinate,
        Func<bool> lMonocleCapture,
        Action lMonocleReleaseAction,
        Action<Guid> lMonocleSelectAction,
        Action<double, double> lMonoclePlaceAction)
    {
        if (!_qMonocleAccess || _qMonoclePointList.Count == 0) { return false; }
        (double lMonocleInput, double lMonocleOutput) = QMonoclePointRead(lMonocleAbscissa, lMonocleOrdinate);
        QMonocleDragStop(lMonocleReleaseAction);
        _qMonocleCaptureFlag = lMonocleCapture();
        foreach (LRegimenPointView lMonoclePoint in _qMonoclePointList)
        {
            (double lMonoclePositionAbscissa, double lMonoclePositionOrdinate) = QMonoclePointPlace(
                lMonoclePoint.LRegimenPointInput, lMonoclePoint.LRegimenPointOutput);
            double lMonocleDeltaAbscissa = lMonoclePositionAbscissa - lMonocleAbscissa;
            double lMonocleDeltaOrdinate = lMonoclePositionOrdinate - lMonocleOrdinate;
            double lMonocleDistance = Math.Sqrt(
                lMonocleDeltaAbscissa * lMonocleDeltaAbscissa + lMonocleDeltaOrdinate * lMonocleDeltaOrdinate);
            if (lMonocleDistance > QMonocleRadius) { continue; }
            QMonocleSurfaceSelect(lMonocleState, lMonoclePoint.LRegimenPointId);
            lMonocleSelectAction(lMonoclePoint.LRegimenPointId);
            return true;
        }

        lMonoclePlaceAction(lMonocleInput, lMonocleOutput);
        if (_qMonocleDrag is null) { QMonocleDragStop(lMonocleReleaseAction); }
        return true;
    }

    internal void QMonocleDragMove(
        QMonocleCurveState lMonocleState,
        double lMonocleAbscissa,
        double lMonocleOrdinate,
        bool lMonoclePressFlag,
        Action lMonocleReleaseAction)
    {
        if (!_qMonocleAccess || _qMonocleDrag is null) { return; }
        if (!lMonoclePressFlag)
        {
            QMonocleDragStop(lMonocleReleaseAction);
            QMonocleSurfaceSync(lMonocleState);
            return;
        }

        (double lMonocleInput, double lMonocleOutput) = QMonoclePointRead(lMonocleAbscissa, lMonocleOrdinate);
        _qMonocleMotion = (Math.Clamp(lMonocleInput, 0, 1), Math.Clamp(lMonocleOutput, 0, 1));
        QMonocleSurfaceSync(lMonocleState);
    }

    internal bool QMonocleDragFinish(
        QMonocleCurveState lMonocleState,
        Action lMonocleReleaseAction,
        Action<Guid, double, double> lMonocleMoveAction)
    {
        if (_qMonocleDrag is { } lMonoclePoint && _qMonocleMotion is { } lMonocleMotion)
            lMonocleMoveAction(lMonoclePoint, lMonocleMotion.Item1, lMonocleMotion.Item2);
        bool lMonocleDragFlag = _qMonocleDrag.HasValue;
        QMonocleDragStop(lMonocleReleaseAction);
        QMonocleSurfaceSync(lMonocleState);
        return lMonocleDragFlag;
    }

    internal void QMonocleDragCancel(QMonocleCurveState lMonocleState)
    {
        _qMonocleDrag = null;
        _qMonocleMotion = null;
        _qMonocleCaptureFlag = false;
        QMonocleSurfaceSync(lMonocleState);
    }

    internal void QMonocleSurfaceClose(QMonocleCurveState lMonocleState)
    {
        _qMonoclePointList = [];
        _qMonocleSelection = null;
        _qMonocleDrag = null;
        _qMonocleMotion = null;
        _qMonocleCaptureFlag = false;
        _qMonocleAccess = false;
        lMonocleState.QMonocleHistogramPath = string.Empty;
        lMonocleState.QMonocleCurvePath = string.Empty;
        lMonocleState.QMonocleDotList.Clear();
    }

    private void QMonocleSurfaceSync(QMonocleCurveState lMonocleState)
    {
        if (_qMonoclePointList.Count == 0)
        {
            lMonocleState.QMonocleCurvePath = string.Empty;
            lMonocleState.QMonocleDotList.Clear();
            return;
        }

        List<(double, double)> lMonocleVertexList = new(_qMonoclePointList.Count);
        List<QMonocleDot> lMonocleDotList = new(_qMonoclePointList.Count);
        foreach (LRegimenPointView lMonoclePoint in _qMonoclePointList)
        {
            (double lMonocleAbscissa, double lMonocleOrdinate) = QMonoclePointResolve(lMonoclePoint);
            lMonocleVertexList.Add((lMonocleAbscissa, lMonocleOrdinate));
            bool lMonocleChosen = lMonoclePoint.LRegimenPointId == _qMonocleSelection;
            double lMonocleRadius = lMonocleChosen ? 4.5 : 3.5;
            lMonocleDotList.Add(new QMonocleDot(
                lMonocleAbscissa - lMonocleRadius,
                lMonocleOrdinate - lMonocleRadius,
                lMonocleRadius * 2.0,
                lMonocleChosen));
        }

        lMonocleState.QMonocleCurvePath = QMonoclePathFormat(lMonocleVertexList);
        if (!lMonocleState.QMonocleDotList.SequenceEqual(lMonocleDotList))
        {
            lMonocleState.QMonocleDotList.Clear();
            foreach (QMonocleDot lMonocleDot in lMonocleDotList) { lMonocleState.QMonocleDotList.Add(lMonocleDot); }
        }
    }

    private (double, double) QMonoclePointResolve(LRegimenPointView lMonoclePoint) =>
        _qMonocleMotion is { } lMonocleMotion && lMonoclePoint.LRegimenPointId == _qMonocleDrag
            ? QMonoclePointPlace(lMonocleMotion.Item1, lMonocleMotion.Item2)
            : QMonoclePointPlace(lMonoclePoint.LRegimenPointInput, lMonoclePoint.LRegimenPointOutput);

    private static (double, double) QMonoclePointPlace(double lMonocleInput, double lMonocleOutput) =>
        (lMonocleInput * QMonocleSurfaceSide, (1.0 - lMonocleOutput) * QMonocleSurfaceSide);

    private static (double, double) QMonoclePointRead(double lMonocleAbscissa, double lMonocleOrdinate) =>
        (lMonocleAbscissa * QMonocleSurfaceScale, 1.0 - lMonocleOrdinate * QMonocleSurfaceScale);

    private void QMonocleDragStop(Action lMonocleReleaseAction)
    {
        _qMonocleDrag = null;
        _qMonocleMotion = null;
        if (_qMonocleCaptureFlag)
        {
            _qMonocleCaptureFlag = false;
            lMonocleReleaseAction();
        }
    }

    private static string QMonoclePathFormat(IReadOnlyList<(double, double)> lMonocleVertexList)
    {
        if (lMonocleVertexList.Count == 0) { return string.Empty; }
        StringBuilder lMonocleBuilder = new(lMonocleVertexList.Count * 12);
        foreach ((double lMonocleAbscissa, double lMonocleOrdinate) in lMonocleVertexList)
        {
            if (lMonocleBuilder.Length > 0) { _ = lMonocleBuilder.Append(' '); }
            _ = lMonocleBuilder.AppendFormat(
                CultureInfo.InvariantCulture,
                "{0:0.##},{1:0.##}",
                lMonocleAbscissa,
                lMonocleOrdinate);
        }

        return lMonocleBuilder.ToString();
    }
}
