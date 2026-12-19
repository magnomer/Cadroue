using System.ComponentModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QMonocleCurve(Func<string, string> lMonoclePhrase)
{
    private readonly QMonocleHistogram _qMonocleHistogram = new();
    private readonly QMonocleSurface _qMonocleSurface = new();
    private readonly QMonocleCurveState _qMonocleState = new();
    private QMonocleEntrance? _qMonocleEntrance;
    private LRegimenPointView[]? _qMonocleChannel;
    private byte? _qMonocleChannelId;
    private Guid? _qMonocleSelectedPoint;
    private bool _qMonocleAccess, _qMonocleWriting, _qMonocleOpenFlag;

    internal QMonocleCurveState QMonocleState => _qMonocleState;

    internal void QMonocleCurveOpen(QMonocleEntrance lMonocleEntrance)
    {
        if (_qMonocleOpenFlag) { return; }
        _qMonocleEntrance = lMonocleEntrance;
        _qMonocleOpenFlag = true;
        _qMonocleWriting = true;
        try
        {
            _qMonocleState.QMonocleChannelCaption = lMonoclePhrase("Inspector.Video.CurveChannel");
            _qMonocleState.QMonocleInputCaption = lMonoclePhrase("Inspector.Video.CurveInput");
            _qMonocleState.QMonocleOutputCaption = lMonoclePhrase("Inspector.Video.CurveOutput");
            _qMonocleState.QMonocleDeleteCaption = lMonoclePhrase("Inspector.Video.CurveDeletePoint");
            _qMonocleState.QMonocleClearCaption = lMonoclePhrase("Inspector.Video.CurveResetChannel");
            _qMonocleState.QMonocleResetCaption = lMonoclePhrase("Inspector.Video.CurveResetAll");
            QMonocleSound.QMonocleOptionsSync(_qMonocleState.QMonocleChannelList,
            [
                ("0", lMonoclePhrase("Inspector.Video.CurveChannelMaster")),
                ("1", lMonoclePhrase("Inspector.Video.CurveChannelRed")),
                ("2", lMonoclePhrase("Inspector.Video.CurveChannelGreen")),
                ("3", lMonoclePhrase("Inspector.Video.CurveChannelBlue")),
            ]);
            _qMonocleState.PropertyChanged += QMonocleStateHandle;
        }
        finally { _qMonocleWriting = false; }
    }

    internal string? QMonocleCurveShow(LRegimenView lMonocleView)
    {
        _qMonocleWriting = true;
        try
        {
            LRegimenCurveView lMonocleCurve = lMonocleView.LRegimenColor.LRegimenColorCurve;
            _qMonocleAccess = lMonocleView.LRegimenPresence && !lMonocleView.LRegimenAccessGuard
                && lMonocleView.LRegimenCapability.LRegimenCurveCapability;
            bool lMonocleBaseAccess = !lMonocleView.LRegimenAccessGuard && lMonocleView.LRegimenPresence;
            bool lMonocleActivity = lMonocleCurve.LRegimenCurveActivity;
            bool lMonocleRetention = lMonocleView.LRegimenRetention.LRegimenCurveRetention;
            _qMonocleEntrance?.QMonocleHeaderSet("curve", 8u,
                lMonocleActivity, lMonocleBaseAccess && (_qMonocleAccess || lMonocleActivity),
                lMonocleRetention, lMonocleBaseAccess && (_qMonocleAccess || lMonocleRetention));
            _qMonocleState.QMonocleAccess = _qMonocleAccess;

            byte lMonocleChannelId = lMonocleCurve.LRegimenCurveChannel;
            if (_qMonocleChannelId != lMonocleChannelId)
                _qMonocleSelectedPoint = null;
            _qMonocleChannelId = lMonocleChannelId;
            _qMonocleState.QMonocleChannelIndex = lMonocleChannelId;
            _qMonocleChannel = lMonocleChannelId switch
            {
                1 => lMonocleCurve.LRegimenCurveRed,
                2 => lMonocleCurve.LRegimenCurveGreen,
                3 => lMonocleCurve.LRegimenCurveBlue,
                _ => lMonocleCurve.LRegimenCurveMaster,
            };
            if (!_qMonocleChannel.Any(lMonoclePoint => lMonoclePoint.LRegimenPointId == _qMonocleSelectedPoint))
            {
                _qMonocleSelectedPoint = _qMonocleChannel
                    .Select(lMonoclePoint => (Guid?)lMonoclePoint.LRegimenPointId).LastOrDefault();
            }

            QMonocleBoxesSync();
            if (lMonocleView.LRegimenPathPresence && lMonocleView.LRegimenPath.Length > 0)
            {
                _qMonocleEntrance?.QMonocleHistogramDefer();
            }
            else
            {
                _qMonocleHistogram.QMonocleHistogramClear();
                _qMonocleEntrance?.QMonocleHistogramClear();
            }

            QMonocleSurfaceSync();
            return QMonocleRule.QMonocleNoticeRead(lMonocleView, _qMonocleAccess, "curve");
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonoclePointSelect(Guid lMonoclePoint)
    {
        _qMonocleSelectedPoint = lMonoclePoint;
        QMonocleBoxesSync();
    }

    internal void QMonoclePointSet(Guid lMonoclePoint)
    {
        _qMonocleSelectedPoint = lMonoclePoint;
        _qMonocleSurface.QMonocleSurfaceSelect(_qMonocleState, lMonoclePoint, false);
        QMonocleBoxesSync();
        QMonocleSurfaceSync();
    }

    internal void QMonocleCurveStart(
        double lMonocleAbscissa,
        double lMonocleOrdinate,
        Func<bool> lMonocleCapture,
        Action lMonocleReleaseAction,
        Action lMonocleHandleAction)
    {
        if (_qMonocleSurface.QMonocleDragStart(
            _qMonocleState, lMonocleAbscissa, lMonocleOrdinate,
            lMonocleCapture, lMonocleReleaseAction, QMonoclePointSelect,
            (lMonocleInput, lMonocleOutput) => _qMonocleEntrance?.QMonocleCurvePlace(lMonocleInput, lMonocleOutput)))
            lMonocleHandleAction();
    }

    internal void QMonocleCurveMove(
        double lMonocleAbscissa,
        double lMonocleOrdinate,
        string lMonocleButton,
        Action lMonocleReleaseAction) =>
        _qMonocleSurface.QMonocleDragMove(
            _qMonocleState, lMonocleAbscissa, lMonocleOrdinate,
            string.Equals(lMonocleButton, "Pressed", StringComparison.Ordinal), lMonocleReleaseAction);

    internal void QMonocleCurveFinish(Action lMonocleReleaseAction, Action lMonocleHandleAction)
    {
        if (_qMonocleSurface.QMonocleDragFinish(_qMonocleState, lMonocleReleaseAction,
            (lMonoclePoint, lMonocleInput, lMonocleOutput) =>
                _qMonocleEntrance?.QMonocleCurveMove(lMonoclePoint, lMonocleInput, lMonocleOutput)))
            lMonocleHandleAction();
    }

    internal void QMonocleCurveCancel() => _qMonocleSurface.QMonocleDragCancel(_qMonocleState);

    internal bool QMonocleHistogramMatch(string lMonocleSource, double lMonocleCursor) =>
        _qMonocleHistogram.QMonocleHistogramMatch(lMonocleSource, lMonocleCursor);

    internal void QMonocleHistogramSet(
        string lMonocleSource, double lMonocleCursor, LRegimenHistogramReply lMonocleData)
    {
        _qMonocleHistogram.QMonocleHistogramSet(lMonocleSource, lMonocleCursor, lMonocleData);
        QMonocleSurfaceSync();
    }

    internal void QMonoclePointRemove()
    {
        if (!_qMonocleWriting && _qMonocleSelectedPoint is { } lMonoclePoint)
            _qMonocleEntrance?.QMonocleCurveRemove(lMonoclePoint);
    }

    internal void QMonocleCurveHide()
    {
        _qMonocleWriting = true;
        try
        {
            _qMonocleAccess = false;
            _qMonocleChannel = null;
            _qMonocleSelectedPoint = null;
            _qMonocleHistogram.QMonocleHistogramClear();
            _qMonocleEntrance?.QMonocleHistogramClear();
            QMonocleBoxesSync();
            _qMonocleSurface.QMonocleSurfaceClose(_qMonocleState);
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleCurveClose()
    {
        if (!_qMonocleOpenFlag) { return; }
        _qMonocleOpenFlag = false;
        _qMonocleState.PropertyChanged -= QMonocleStateHandle;
        QMonocleCurveHide();
        _qMonocleState.QMonocleChannelList.Clear();
    }

    private void QMonocleStateHandle(object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent)
    {
        if (_qMonocleWriting) { return; }
        if (lMonocleEvent.PropertyName == nameof(QMonocleCurveState.QMonocleChannelIndex))
        {
            if (_qMonocleState.QMonocleChannelList.ElementAtOrDefault(_qMonocleState.QMonocleChannelIndex)
                is { } lMonocleItem)
            {
                _qMonocleSelectedPoint = null;
                _qMonocleEntrance?.QMonocleCurveSelect(lMonocleItem.QMonocleCode);
            }
        }
        else if (lMonocleEvent.PropertyName is nameof(QMonocleCurveState.QMonocleInputValue)
            or nameof(QMonocleCurveState.QMonocleOutputValue)
            && _qMonocleAccess && _qMonocleSelectedPoint is { } lMonoclePoint)
        {
            _qMonocleEntrance?.QMonocleCurveUpdate(
                lMonoclePoint, _qMonocleState.QMonocleInputValue, _qMonocleState.QMonocleOutputValue);
        }
    }

    private void QMonocleBoxesSync()
    {
        bool lMonocleGuard = _qMonocleWriting;
        _qMonocleWriting = true;
        try
        {
            if (_qMonocleChannel is { } lMonocleChannel)
            {
                int lMonocleIndex = 0;
                foreach (LRegimenPointView lMonocleChoice in lMonocleChannel)
                {
                    if (lMonocleChoice.LRegimenPointId != _qMonocleSelectedPoint)
                    {
                        lMonocleIndex++;
                        continue;
                    }
                    bool lMonocleInterior = lMonocleIndex > 0 && lMonocleIndex + 1 < lMonocleChannel.Length;
                    _qMonocleState.QMonocleInputValue =
                        QMonocleEntrance.QMonoclePercentFormat(lMonocleChoice.LRegimenPointInput);
                    _qMonocleState.QMonocleOutputValue =
                        QMonocleEntrance.QMonoclePercentFormat(lMonocleChoice.LRegimenPointOutput);
                    _qMonocleState.QMonocleInputAccess =
                        _qMonocleState.QMonocleDeleteAccess = _qMonocleAccess && lMonocleInterior;
                    _qMonocleState.QMonocleOutputAccess = _qMonocleAccess;
                    return;
                }
            }

            _qMonocleState.QMonocleInputValue = string.Empty;
            _qMonocleState.QMonocleOutputValue = string.Empty;
            _qMonocleState.QMonocleInputAccess =
                _qMonocleState.QMonocleOutputAccess =
                _qMonocleState.QMonocleDeleteAccess = false;
        }
        finally { _qMonocleWriting = lMonocleGuard; }
    }

    private void QMonocleSurfaceSync() =>
        _qMonocleSurface.QMonocleSurfaceDraw(
            _qMonocleState, _qMonocleAccess, _qMonocleChannel ?? [], _qMonocleSelectedPoint,
            _qMonocleHistogram.QMonocleHistogramBuild(_qMonocleChannelId));
}
