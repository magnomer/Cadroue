using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QMonocleGesture
{
    private readonly QMonocleGestureState _qMonocleState = new();
    private QMonocleEntrance? _qMonocleEntrance;
    private Action<bool>? _qMonoclePickerAction;
    private LRegimenView? _qMonocleView;
    private double _qMonocleStageWidth, _qMonocleStageHeight;
    private bool _qMonocleStagePresence;
    private (double Abscissa, double Ordinate)? _qMonocleOrigin;
    private uint _qMonocleMode;

    internal QMonocleGestureState QMonocleState => _qMonocleState;

    internal void QMonocleGestureOpen(QMonocleEntrance lMonocleEntrance, Action<bool>? lMonoclePickerAction = null) =>
        (_qMonocleEntrance, _qMonoclePickerAction) = (lMonocleEntrance, lMonoclePickerAction);

    internal void QMonocleStageSet(double lMonocleWidth, double lMonocleHeight, bool lMonoclePresence)
    {
        _qMonocleStageWidth = lMonocleWidth;
        _qMonocleStageHeight = lMonocleHeight;
        _qMonocleStagePresence = lMonoclePresence;
        QMonocleGestureCancel();
    }

    internal bool QMonocleGestureDraw(LRegimenView lMonocleView, uint lMonocleMode)
    {
        QMonocleGestureCancel();
        if (!_qMonocleStagePresence || _qMonocleStageWidth <= 0 || _qMonocleStageHeight <= 0
            || !lMonocleView.LRegimenSourceVideo || lMonocleView.LRegimenSourceWidth <= 0
            || lMonocleView.LRegimenSourceHeight <= 0) { return false; }

        double lMonocleWidth = lMonocleView.LRegimenSourceWidth;
        double lMonocleHeight = lMonocleView.LRegimenSourceHeight;
        if (lMonocleView.LRegimenCrop is { LRegimenCropActivation: true, LRegimenCropRotation: 1 or 3 })
            (lMonocleWidth, lMonocleHeight) = (lMonocleHeight, lMonocleWidth);
        double lMonocleScale = Math.Min(
            _qMonocleStageWidth * Math.Pow(lMonocleWidth, -1),
            _qMonocleStageHeight * Math.Pow(lMonocleHeight, -1));
        double lMonocleCanvasWidth = lMonocleWidth * lMonocleScale;
        double lMonocleCanvasHeight = lMonocleHeight * lMonocleScale;
        _qMonocleState.QMonocleCanvasWidth = lMonocleCanvasWidth;
        _qMonocleState.QMonocleCanvasHeight = lMonocleCanvasHeight;
        _qMonocleState.QMonocleAbscissa = (_qMonocleStageWidth - lMonocleCanvasWidth) / 2;
        _qMonocleState.QMonocleOrdinate = (_qMonocleStageHeight - lMonocleCanvasHeight) / 2;
        _qMonocleState.QMonocleFramePresence = false;
        _qMonocleView = lMonocleView;
        _qMonocleMode = lMonocleMode;
        _qMonocleState.QMonoclePresence = true;
        _qMonoclePickerAction?.Invoke(lMonocleMode == 4);
        return true;
    }

    internal void QMonocleGestureCancel()
    {
        bool lMonocleDrawing = _qMonocleView is not null && _qMonocleMode == 0;
        _qMonocleView = null;
        _qMonocleOrigin = null;
        _qMonocleState.QMonocleFramePresence = false;
        _qMonocleState.QMonoclePresence = false;
        _qMonoclePickerAction?.Invoke(false);
        if (lMonocleDrawing) { _qMonocleEntrance?.QMonocleDrawingCancel(); }
    }

    internal void QMonocleKeyHandle(string lMonocleKey, Action lMonocleHandleAction)
    {
        if (_qMonocleView is null || lMonocleKey != "Escape") { return; }
        QMonocleGestureCancel();
        lMonocleHandleAction();
    }

    internal void QMonocleGestureStart(
        double lMonocleAbscissa, double lMonocleOrdinate,
        Func<bool> lMonocleCapture, Action lMonocleHandleAction)
    {
        if (_qMonocleView is null) { return; }
        if (lMonocleCapture()) { _qMonocleOrigin = (lMonocleAbscissa, lMonocleOrdinate); }
        lMonocleHandleAction();
    }

    internal void QMonocleGestureMove(double lMonocleAbscissa, double lMonocleOrdinate)
    {
        if (_qMonocleMode != 0 || _qMonocleOrigin is not { } lMonocleOrigin) { return; }
        double lMonocleEdge = Math.Min(lMonocleOrigin.Abscissa, lMonocleAbscissa);
        double lMonocleTop = Math.Min(lMonocleOrigin.Ordinate, lMonocleOrdinate);
        _qMonocleState.QMonocleFrameAbscissa = lMonocleEdge;
        _qMonocleState.QMonocleFrameOrdinate = lMonocleTop;
        _qMonocleState.QMonocleFrameWidth = Math.Abs(lMonocleAbscissa - lMonocleOrigin.Abscissa);
        _qMonocleState.QMonocleFrameHeight = Math.Abs(lMonocleOrdinate - lMonocleOrigin.Ordinate);
        _qMonocleState.QMonocleFramePresence = true;
    }

    internal void QMonocleGestureRelease(
        double lMonocleAbscissa, double lMonocleOrdinate,
        Action lMonocleReleaseAction, Action lMonocleHandleAction)
    {
        try
        {
            if (_qMonocleView is not { } lMonocleView || _qMonocleOrigin is not { } lMonocleOrigin) { return; }
            double lMonocleCanvasWidth = _qMonocleState.QMonocleCanvasWidth;
            double lMonocleCanvasHeight = _qMonocleState.QMonocleCanvasHeight;
            (double lMonocleEndAbscissa, double lMonocleEndOrdinate) = QMonoclePointRead(
                lMonocleAbscissa, lMonocleOrdinate,
                lMonocleCanvasWidth, lMonocleCanvasHeight, lMonocleView.LRegimenCrop);
            uint lMonocleMode = _qMonocleMode;
            QMonocleGestureCancel();
            if (lMonocleMode != 0)
            {
                if (lMonocleAbscissa >= 0 && lMonocleAbscissa <= lMonocleCanvasWidth
                    && lMonocleOrdinate >= 0 && lMonocleOrdinate <= lMonocleCanvasHeight)
                    _qMonocleEntrance?.QMonocleSampleHandle(lMonocleMode,
                        Math.Min(Math.BitDecrement(1d), lMonocleEndAbscissa),
                        Math.Min(Math.BitDecrement(1d), lMonocleEndOrdinate));
                lMonocleHandleAction();
                return;
            }

            (double lMonocleOriginAbscissa, double lMonocleOriginOrdinate) = QMonoclePointRead(
                lMonocleOrigin.Abscissa, lMonocleOrigin.Ordinate,
                lMonocleCanvasWidth, lMonocleCanvasHeight, lMonocleView.LRegimenCrop);
            double lMonocleEdge = Math.Min(lMonocleOriginAbscissa, lMonocleEndAbscissa);
            double lMonocleTop = Math.Min(lMonocleOriginOrdinate, lMonocleEndOrdinate);
            double lMonocleRight = Math.Max(lMonocleOriginAbscissa, lMonocleEndAbscissa);
            double lMonocleBottom = Math.Max(lMonocleOriginOrdinate, lMonocleEndOrdinate);
            if (lMonocleRight == lMonocleEdge || lMonocleBottom == lMonocleTop)
            {
                lMonocleHandleAction();
                return;
            }

            int lMonocleAreaAbscissa = (int)Math.Floor(lMonocleEdge * lMonocleView.LRegimenSourceWidth);
            int lMonocleCropTop = (int)Math.Floor(lMonocleTop * lMonocleView.LRegimenSourceHeight);
            int lMonocleCropRight = (int)Math.Ceiling(lMonocleRight * lMonocleView.LRegimenSourceWidth);
            int lMonocleCropBottom = (int)Math.Ceiling(lMonocleBottom * lMonocleView.LRegimenSourceHeight);
            _qMonocleEntrance?.QMonocleCropHandle(lMonocleAreaAbscissa, lMonocleCropTop,
                lMonocleCropRight - lMonocleAreaAbscissa, lMonocleCropBottom - lMonocleCropTop);
            lMonocleHandleAction();
        }
        finally
        {
            lMonocleReleaseAction();
        }
    }

    private static (double Abscissa, double Ordinate) QMonoclePointRead(
        double lMonocleAbscissa, double lMonocleOrdinate,
        double lMonocleWidth, double lMonocleHeight, LRegimenCropView lMonocleCrop)
    {
        double lMonocleNormalAbscissa = Math.Clamp(lMonocleAbscissa * Math.Pow(lMonocleWidth, -1), 0, 1);
        double lMonocleNormalOrdinate = Math.Clamp(lMonocleOrdinate * Math.Pow(lMonocleHeight, -1), 0, 1);
        if (!lMonocleCrop.LRegimenCropActivation) { return (lMonocleNormalAbscissa, lMonocleNormalOrdinate); }
        (lMonocleNormalAbscissa, lMonocleNormalOrdinate) = lMonocleCrop.LRegimenCropRotation switch
        {
            1 => (lMonocleNormalOrdinate, 1 - lMonocleNormalAbscissa),
            2 => (1 - lMonocleNormalAbscissa, 1 - lMonocleNormalOrdinate),
            3 => (1 - lMonocleNormalOrdinate, lMonocleNormalAbscissa),
            _ => (lMonocleNormalAbscissa, lMonocleNormalOrdinate),
        };
        return (lMonocleCrop.LRegimenHorizontalFlip ? 1 - lMonocleNormalAbscissa : lMonocleNormalAbscissa,
            lMonocleCrop.LRegimenVerticalFlip ? 1 - lMonocleNormalOrdinate : lMonocleNormalOrdinate);
    }
}
