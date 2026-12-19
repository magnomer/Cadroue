using System.ComponentModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QMonocleCrop(Func<string, string> lMonoclePhrase)
{
    private readonly QMonocleCropState _qMonocleState = new();
    private QMonocleEntrance? _qMonocleEntrance;
    private bool _qMonocleWriting, _qMonocleOpenFlag, _qMonocleRatioFocus, _qMonocleRatioFlag;

    internal QMonocleCropState QMonocleState => _qMonocleState;

    internal void QMonocleCropOpen(QMonocleEntrance lMonocleEntrance)
    {
        if (_qMonocleOpenFlag) { return; }
        _qMonocleEntrance = lMonocleEntrance;
        _qMonocleOpenFlag = true;
        _qMonocleWriting = true;
        try
        {
            _qMonocleState.QMonocleDrawCaption = lMonoclePhrase("Inspector.Crop.Tool");
            _qMonocleState.QMonocleDrawTip = lMonoclePhrase("Inspector.Crop.DrawTooltip");
            _qMonocleState.QMonocleFlipCaption = lMonoclePhrase("Inspector.Crop.Flip");
            _qMonocleState.QMonocleHorizontalCaption = lMonoclePhrase("Inspector.Crop.Horizontal");
            _qMonocleState.QMonocleVerticalCaption = lMonoclePhrase("Inspector.Crop.Vertical");
            _qMonocleState.QMonocleRotateCaption = lMonoclePhrase("Inspector.Crop.Rotate");
            _qMonocleState.QMonocleTopCaption = lMonoclePhrase("Inspector.Crop.Top");
            _qMonocleState.QMonocleLeftCaption = lMonoclePhrase("Inspector.Crop.Left");
            _qMonocleState.QMonocleRightCaption = lMonoclePhrase("Inspector.Crop.Right");
            _qMonocleState.QMonocleBottomCaption = lMonoclePhrase("Inspector.Crop.Bottom");
            _qMonocleState.QMonocleResolutionTip = lMonoclePhrase("Inspector.Crop.Resolution");
            _qMonocleState.QMonocleResetCaption = lMonoclePhrase("Inspector.Crop.Reset");
            _qMonocleState.QMonocleResetTip = lMonoclePhrase("Inspector.Crop.ResetTooltip");
            _qMonocleState.QMonocleRatioCaption = lMonoclePhrase("Inspector.Crop.Ratio");
            _qMonocleState.QMonocleFixedCaption = lMonoclePhrase("Inspector.Crop.FixedRatio");
            _qMonocleState.QMonocleLenientCaption = lMonoclePhrase("Inspector.Crop.Lenient");
            _qMonocleState.QMonocleLenientTip = lMonoclePhrase("Inspector.Crop.LenientTooltip");

            string[] lMonocleRotations = ["None", "Clockwise90", "Degrees180", "Clockwise270"];
            QMonocleSound.QMonocleOptionsSync(_qMonocleState.QMonocleRotateList,
                lMonocleRotations.Select((lMonocleKey, lMonocleIndex) =>
                    (lMonocleIndex.ToString(), lMonoclePhrase("Inspector.Crop." + lMonocleKey))).ToArray());
            QMonocleSound.QMonocleOptionsSync(_qMonocleState.QMonocleRatioList,
                new[] { "", "16:9", "9:16", "4:3", "3:4", "1:1", "21:9" }.Select(lMonocleRatio =>
                    (lMonocleRatio, lMonocleRatio.Length == 0
                        ? lMonoclePhrase("Inspector.Crop.RatioCustom") : lMonocleRatio)).ToArray());

            _qMonocleState.PropertyChanged += QMonocleStateHandle;
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleCropShow(LRegimenView lMonocleView)
    {
        _qMonocleWriting = true;
        try
        {
            LRegimenCropView lMonocleCrop = lMonocleView.LRegimenCrop;
            LRegimenCapabilityView lMonocleCapability = lMonocleView.LRegimenCapability;
            bool lMonocleAccess = !lMonocleView.LRegimenAccessGuard;
            bool lMonocleFlag = lMonocleAccess && lMonocleCapability.LRegimenCropCapability;
            _qMonocleEntrance?.QMonocleHeaderSet("crop", 0u,
                lMonocleCrop.LRegimenCropActivation,
                lMonocleAccess && (lMonocleCapability.LRegimenCropCapability
                    || lMonocleCapability.LRegimenFlipCapability || lMonocleCapability.LRegimenRotationCapability),
                lMonocleView.LRegimenRetention.LRegimenCropRetention,
                lMonocleAccess,
                lMonocleApplyTip: lMonoclePhrase("Inspector.Crop.ApplyTooltip"),
                lMonoclePersistTip: lMonoclePhrase("Inspector.Crop.PersistentTooltip"));
            _qMonocleState.QMonocleStackAccess = lMonocleAccess && lMonocleCrop.LRegimenCropActivation;
            _qMonocleState.QMonocleDrawing = false;
            _qMonocleState.QMonocleDrawAccess = lMonocleFlag && lMonocleView.LRegimenSourceVideo;
            _qMonocleState.QMonocleHorizontalState = lMonocleCrop.LRegimenHorizontalFlip;
            _qMonocleState.QMonocleVerticalState = lMonocleCrop.LRegimenVerticalFlip;
            _qMonocleState.QMonocleFlipAccess = lMonocleCapability.LRegimenFlipCapability;
            _qMonocleState.QMonocleRotateAccess = lMonocleCapability.LRegimenRotationCapability;
            _qMonocleState.QMonocleRotateIndex = lMonocleCrop.LRegimenCropRotation;
            _qMonocleState.QMonocleEdgeAccess = lMonocleFlag;
            _qMonocleState.QMonocleLeftInput = QMonocleRule.QMonocleFormat(lMonocleCrop.LRegimenLeftEdge, 0);
            _qMonocleState.QMonocleTopInput = QMonocleRule.QMonocleFormat(lMonocleCrop.LRegimenTopEdge, 0);
            _qMonocleState.QMonocleRightInput = QMonocleRule.QMonocleFormat(lMonocleCrop.LRegimenRightEdge, 0);
            _qMonocleState.QMonocleBottomInput = QMonocleRule.QMonocleFormat(lMonocleCrop.LRegimenBottomEdge, 0);

            long lMonocleWidth = (long)lMonocleView.LRegimenSourceWidth
                - lMonocleCrop.LRegimenLeftEdge - lMonocleCrop.LRegimenRightEdge;
            long lMonocleHeight = (long)lMonocleView.LRegimenSourceHeight
                - lMonocleCrop.LRegimenTopEdge - lMonocleCrop.LRegimenBottomEdge;
            if (lMonocleCrop.LRegimenCropRotation is 1 or 3)
                (lMonocleWidth, lMonocleHeight) = (lMonocleHeight, lMonocleWidth);
            _qMonocleState.QMonocleResolution = lMonocleWidth > 0 && lMonocleHeight > 0
                ? $"{lMonocleWidth} × {lMonocleHeight}" : "—";
            _qMonocleState.QMonocleResetAccess = lMonocleAccess;
            QMonocleRatioApply(lMonocleCrop, lMonocleFlag);
            QMonocleRatioShow(lMonocleCrop, lMonocleWidth, lMonocleHeight);
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleDrawToggle()
    {
        if (_qMonocleWriting) { return; }
        bool lMonocleFlag = !_qMonocleState.QMonocleDrawing;
        _qMonocleState.QMonocleDrawing = lMonocleFlag;
        _qMonocleEntrance?.QMonocleCropSelect("drawing", lMonocleFlag ? "1" : "0");
    }

    internal void QMonocleFlagToggle(string lMonocleFlag)
    {
        (Func<bool> Read, Action<bool> Write) lMonocleTarget = lMonocleFlag switch
        {
            "horizontal" => (() => _qMonocleState.QMonocleHorizontalState,
                lMonocleValue => _qMonocleState.QMonocleHorizontalState = lMonocleValue),
            "vertical" => (() => _qMonocleState.QMonocleVerticalState,
                lMonocleValue => _qMonocleState.QMonocleVerticalState = lMonocleValue),
            "fixed" => (() => _qMonocleState.QMonocleFixedState,
                lMonocleValue => _qMonocleState.QMonocleFixedState = lMonocleValue),
            _ => (() => _qMonocleState.QMonocleLenientState,
                lMonocleValue => _qMonocleState.QMonocleLenientState = lMonocleValue),
        };
        QMonocleRule.QMonocleToggleRun(
            ref _qMonocleWriting, lMonocleTarget.Read, lMonocleTarget.Write,
            lMonocleValue => _qMonocleEntrance?.QMonocleFlagSet(lMonocleFlag, lMonocleValue));
    }

    internal void QMonocleDrawingCancel() => _qMonocleState.QMonocleDrawing = false;

    internal void QMonocleFocusSet(object? lMonoclePresence)
    {
        bool lMonocleFocusFlag = lMonoclePresence is true;
        _qMonocleRatioFocus = lMonocleFocusFlag;
        if (!lMonocleFocusFlag && _qMonocleRatioFlag && !_qMonocleWriting)
        {
            _qMonocleRatioFlag = false;
            _qMonocleEntrance?.QMonocleRatioSet(_qMonocleState.QMonocleRatioWidth, _qMonocleState.QMonocleRatioHeight);
        }
    }

    internal void QMonocleCropHide()
    {
        _qMonocleWriting = true;
        try
        {
            _qMonocleRatioFocus = false;
            _qMonocleRatioFlag = false;
            _qMonocleState.QMonocleDrawing = false;
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleCropClose()
    {
        if (!_qMonocleOpenFlag) { return; }
        _qMonocleOpenFlag = false;
        _qMonocleState.PropertyChanged -= QMonocleStateHandle;
        QMonocleCropHide();
        _qMonocleState.QMonocleRotateList.Clear();
        _qMonocleState.QMonocleRatioList.Clear();
    }

    private void QMonocleRatioApply(LRegimenCropView lMonocleCrop, bool lMonocleFlag)
    {
        int lMonocleChoice = 0;
        int lMonocleIndex = 0;
        foreach (QMonocleOption lMonocleOption in _qMonocleState.QMonocleRatioList)
        {
            if (lMonocleOption.QMonocleCode.Split(':') is [var lMonocleWidth, var lMonocleHeight]
                && uint.TryParse(lMonocleWidth, out uint lMonocleRatioWidth)
                && uint.TryParse(lMonocleHeight, out uint lMonocleRatioHeight)
                && lMonocleCrop.LRegimenRatioWidth != 0
                && (ulong)lMonocleCrop.LRegimenRatioWidth * lMonocleRatioHeight
                    == (ulong)lMonocleCrop.LRegimenRatioHeight * lMonocleRatioWidth)
            {
                lMonocleChoice = lMonocleIndex;
                break;
            }
            lMonocleIndex++;
        }

        if (!_qMonocleRatioFocus)
        {
            _qMonocleState.QMonocleRatioIndex = lMonocleChoice;
            _qMonocleState.QMonocleRatioWidth = QMonocleRule.QMonocleFormat(lMonocleCrop.LRegimenRatioWidth, 0);
            _qMonocleState.QMonocleRatioHeight = QMonocleRule.QMonocleFormat(lMonocleCrop.LRegimenRatioHeight, 0);
        }
        _qMonocleState.QMonocleFixedState = lMonocleCrop.LRegimenRatioFixation;
        _qMonocleState.QMonocleLenientState = lMonocleCrop.LRegimenRatioTolerance;
        _qMonocleState.QMonocleLenientAccess = lMonocleFlag && lMonocleCrop.LRegimenRatioFixation;
    }

    private void QMonocleRatioShow(LRegimenCropView lMonocleCrop, long lMonocleWidth, long lMonocleHeight)
    {
        _qMonocleState.QMonocleRatioNotice = string.Empty;
        if (!lMonocleCrop.LRegimenRatioFixation || lMonocleWidth <= 0 || lMonocleHeight <= 0) { return; }
        long lMonocleRatioWidth = lMonocleCrop.LRegimenRatioWidth;
        long lMonocleRatioHeight = lMonocleCrop.LRegimenRatioHeight;
        if (lMonocleRatioWidth == 0 || lMonocleRatioHeight == 0)
        {
            _qMonocleState.QMonocleRatioNotice = lMonoclePhrase("Inspector.Crop.RatioError");
            return;
        }
        long lMonocleTarget = lMonocleHeight * lMonocleRatioWidth;
        long lMonocleDelta = lMonocleWidth * lMonocleRatioHeight - lMonocleTarget;
        if (lMonocleDelta == 0
            || (lMonocleCrop.LRegimenRatioTolerance && Math.Abs(lMonocleDelta) <= lMonocleTarget / 100))
            return;
        long lMonocleDivisor = lMonocleDelta > 0 ? lMonocleRatioHeight : lMonocleRatioWidth;
        long lMonocleAmount = Math.DivRem(Math.Abs(lMonocleDelta) - 1, lMonocleDivisor, out _) + 1;
        _qMonocleState.QMonocleRatioNotice = string.Format(lMonoclePhrase(lMonocleDelta > 0
            ? "Inspector.Crop.WidthMismatch" : "Inspector.Crop.HeightMismatch"), lMonocleAmount);
    }

    private void QMonocleStateHandle(object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent)
    {
        if (_qMonocleWriting) { return; }
        if (lMonocleEvent.PropertyName == nameof(QMonocleCropState.QMonocleRotateIndex))
        {
            if (_qMonocleState.QMonocleRotateList.ElementAtOrDefault(_qMonocleState.QMonocleRotateIndex)
                is { } lMonocleItem)
                _qMonocleEntrance?.QMonocleCropSelect("rotation", lMonocleItem.QMonocleCode);
        }
        else if (lMonocleEvent.PropertyName == nameof(QMonocleCropState.QMonocleRatioIndex))
        {
            if (_qMonocleState.QMonocleRatioList.ElementAtOrDefault(_qMonocleState.QMonocleRatioIndex)
                is { QMonocleCode.Length: > 0 } lMonocleItem)
                _qMonocleEntrance?.QMonocleRatioSet(lMonocleItem.QMonocleCode, string.Empty);
        }
        else if (lMonocleEvent.PropertyName == nameof(QMonocleCropState.QMonocleLeftInput))
            _qMonocleEntrance?.QMonocleSlotUpdate("left", _qMonocleState.QMonocleLeftInput);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleCropState.QMonocleTopInput))
            _qMonocleEntrance?.QMonocleSlotUpdate("top", _qMonocleState.QMonocleTopInput);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleCropState.QMonocleRightInput))
            _qMonocleEntrance?.QMonocleSlotUpdate("right", _qMonocleState.QMonocleRightInput);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleCropState.QMonocleBottomInput))
            _qMonocleEntrance?.QMonocleSlotUpdate("bottom", _qMonocleState.QMonocleBottomInput);
        else if (lMonocleEvent.PropertyName is nameof(QMonocleCropState.QMonocleRatioWidth)
            or nameof(QMonocleCropState.QMonocleRatioHeight))
        {
            if (_qMonocleRatioFocus) _qMonocleRatioFlag = true;
            else _qMonocleEntrance?.QMonocleRatioSet(
                _qMonocleState.QMonocleRatioWidth, _qMonocleState.QMonocleRatioHeight);
        }
    }
}
