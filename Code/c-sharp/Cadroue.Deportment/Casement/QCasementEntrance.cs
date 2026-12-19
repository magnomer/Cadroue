using Cadroue.Capsule;

namespace Cadroue.Deportment;

public sealed class QCasementEntrance
{
    private const byte QCasementCaptionRed = 0xDC;
    private const byte QCasementCaptionGreen = 0xE8;
    private const byte QCasementCaptionBlue = 0xF7;

    private readonly LCasementEntrance _lCasementPlatform;
    private LCellarEntrance _lCasementCellar;
    private LGeodesyEntrance _lCasementGeodesy;
    private LRiggingEntrance _lCasementRigging;
    private LLacquerEntrance _lCasementLacquer;
    private readonly Dictionary<QCasementKind, QCasementFrame> _qCasementFrames = [];
    private nint _qCasementOwner;
    private Action? _qCasementOwnerCloser;
    private Func<bool>? _qCasementOwnerGuard;
    private bool _qCasementOwnerLimit;
    private bool _qCasementOwnerTint;
    private double? _qCasementPendingWidth;

    private QCasementEntrance(
        LCasementEntrance lCasementPlatform, LCellarEntrance lCasementCellar, LGeodesyEntrance lCasementGeodesy,
        LRiggingEntrance lCasementRigging, LLacquerEntrance lCasementLacquer) =>
        (_lCasementPlatform, _lCasementCellar, _lCasementGeodesy, _lCasementRigging, _lCasementLacquer) =
        (lCasementPlatform, lCasementCellar, lCasementGeodesy, lCasementRigging, lCasementLacquer);

    public event Action<object>? QCasementShellAlteration;
    public event Action<object>? QCasementAboutAlteration;
    public event Action<object>? QCasementDiagnosticAlteration;
    public event Action<object>? QCasementPromptAlteration;
    public event Action<object>? QCasementJournalAlteration;
    public event Action<object>? QCasementChordAlteration;
    public event Action<object>? QCasementOptionAlteration;
    public event Action<object>? QCasementEncodingAlteration;
    public event Action<object>? QCasementResultAlteration;
    public event Action<object>? QCasementMonitorAlteration;
    public event Action<object>? QCasementPreviewAlteration;

    public static QCasementEntrance QCasementEntranceCreate() =>
        new(LCasementEntrance.LCasementEntranceCreate(), LCellarEntrance.LCellarEntranceCreate(),
            LGeodesyEntrance.LGeodesyEntranceCreate(), LRiggingEntrance.LRiggingEntranceCreate(),
            LLacquerEntrance.LLacquerEntranceCreate());

    public void QCasementEntranceAttach(
        LCellarEntrance lCasementCellar, LGeodesyEntrance lCasementGeodesy,
        LRiggingEntrance lCasementRigging, LLacquerEntrance lCasementLacquer) =>
        (_lCasementCellar, _lCasementGeodesy, _lCasementRigging, _lCasementLacquer) =
        (lCasementCellar, lCasementGeodesy, lCasementRigging, lCasementLacquer);

    public bool QCasementEntranceCheck(QCasementKind lCasementKind) => _qCasementFrames.ContainsKey(lCasementKind);

    public nint QCasementFrameRead(QCasementKind lCasementKind) =>
        _qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFound)
        && lCasementFound.QCasementFramePointer != 0
            ? lCasementFound.QCasementFramePointer
            : _qCasementOwner;

    public nint QCasementOwnerRead() => _qCasementOwner;

    public void QCasementEntranceClose(QCasementKind lCasementKind)
    {
        if (!_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFrame)) { return; }
        if (lCasementFrame.QCasementFramePointer != 0)
        { _lCasementPlatform.LCasementCloseRun(lCasementFrame.QCasementFramePointer); }
        else { lCasementFrame.QCasementCloseHandler?.Invoke(); }
    }

    public void QCasementEntranceClose()
    {
        foreach (QCasementKind lCasementKind in _qCasementFrames.Keys.ToArray())
        { QCasementEntranceClose(lCasementKind); }
    }

    public void QCasementFloatApply(QCasementKind lCasementKind, QCasementFloat lCasementFloat)
    {
        if (!_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFrame)) { return; }
        lCasementFrame.QCasementFrameFloat = lCasementFloat;
        if (lCasementFrame.QCasementFramePointer != 0)
        { QCasementFloatCommit(lCasementFrame.QCasementFramePointer, lCasementFloat); }
    }

    public void QCasementMinimizeRun() => _lCasementPlatform.LCasementMinimizeRun(_qCasementOwner);
    public static void QCasementMinimizeRun(object? lCasementSource)
    {
        LCasementEntrance lCasementPlatform = LCasementEntrance.LCasementEntranceCreate();
        lCasementPlatform.LCasementMinimizeRun(lCasementPlatform.LCasementHandleRead(lCasementSource));
    }
    public void QCasementMaximizeToggle() => QCasementMaximizeRun(_lCasementPlatform, _qCasementOwner);
    public static void QCasementMaximizeToggle(object? lCasementSource)
    {
        LCasementEntrance lCasementPlatform = LCasementEntrance.LCasementEntranceCreate();
        QCasementMaximizeRun(lCasementPlatform, lCasementPlatform.LCasementHandleRead(lCasementSource));
    }
    private static void QCasementMaximizeRun(LCasementEntrance lCasementPlatform, nint lCasementWindow)
    {
        if (lCasementWindow == 0) { return; }
        if (lCasementPlatform.LCasementMaximizedCheck(lCasementWindow))
        { lCasementPlatform.LCasementRestoreRun(lCasementWindow); }
        else { lCasementPlatform.LCasementMaximizeRun(lCasementWindow); }
    }
    public void QCasementOwnerClose()
    {
        if (_qCasementOwner != 0) { _lCasementPlatform.LCasementCloseRun(_qCasementOwner); }
        else { _qCasementOwnerCloser?.Invoke(); }
    }

    public void QCasementWidthApply(double lCasementWidth)
    {
        _qCasementPendingWidth = lCasementWidth;
        if (_qCasementOwner == 0
            || _lCasementPlatform.LCasementMinimizedCheck(_qCasementOwner)
            || _lCasementPlatform.LCasementMaximizedCheck(_qCasementOwner))
        { return; }
        if (_lCasementPlatform.LCasementBoundsRead(_qCasementOwner) is { } lCasementBounds
            && lCasementBounds.LCasementBoundsWidth < lCasementWidth)
        {
            _lCasementPlatform.LCasementBoundsSet(
                _qCasementOwner, null, null, lCasementWidth, lCasementBounds.LCasementBoundsHeight);
        }
    }

    public Action QCasementShellAttach(object lCasementModel)
    {
        QCasementShellAlteration?.Invoke(lCasementModel);
        return QCasementOwnerDetach;
    }
    public void QCasementOwnerHook(Action lCasementCloseAction) => _qCasementOwnerCloser = lCasementCloseAction;
    public void QCasementGuardSet(Func<bool>? lCasementGuard) => _qCasementOwnerGuard = lCasementGuard;
    public void QCasementCloseHandle(Action lCasementCancelAction)
    {
        if (_qCasementOwnerGuard?.Invoke() == false) { lCasementCancelAction(); return; }
        QCasementOwnerSave();
    }
    public void QCasementOwnerAttach(object? lCasementSource)
    {
        nint lCasementPointer = _lCasementPlatform.LCasementHandleRead(lCasementSource);
        _qCasementOwner = lCasementPointer;
        if (lCasementPointer == 0) { return; }
        _qCasementOwnerLimit = _lCasementRigging.LRiggingEntranceHook(lCasementPointer);
        QCasementTintApply(lCasementPointer);
        _qCasementOwnerTint = true;
    }

    public void QCasementOwnerPrepare(
        double lCasementMinimumWidth, double lCasementMinimumHeight,
        Action<double, double> lCasementSizeAction, Action<double, double> lCasementOriginAction) =>
        _ = QCasementPlacementRestore(0, LCellarWindow.LCellarMainFrame, true,
            lCasementMinimumWidth, lCasementMinimumHeight, lCasementSizeAction, lCasementOriginAction);

    public void QCasementOwnerLoad()
    {
        if (_qCasementOwner != 0 && _qCasementPendingWidth is { } lCasementWidth)
        { QCasementWidthApply(lCasementWidth); }
    }

    public void QCasementOwnerSave() => QCasementPlacementSave(_qCasementOwner, LCellarWindow.LCellarMainFrame);

    public void QCasementOwnerDetach()
    {
        QCasementHandleRelease(_qCasementOwner, _qCasementOwnerLimit, _qCasementOwnerTint);
        (_qCasementOwnerLimit, _qCasementOwnerTint, _qCasementOwner, _qCasementOwnerCloser) = (false, false, 0, null);
    }

    public bool QCasementEntranceShow(
        QCasementKind lCasementKind, object lCasementModel, QCasementOption lCasementOption)
    {
        if (_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementCurrent))
        {
            if (!lCasementOption.QCasementModalState)
            {
                if (_lCasementPlatform.LCasementMinimizedCheck(lCasementCurrent.QCasementFramePointer))
                { _lCasementPlatform.LCasementRestoreRun(lCasementCurrent.QCasementFramePointer); }
                _lCasementPlatform.LCasementActivateRun(lCasementCurrent.QCasementFramePointer);
                lCasementCurrent.QCasementActivateHandler?.Invoke();
            }

            return false;
        }
        Action<object>? lCasementHandler = QCasementHandlerRead(lCasementKind);
        if (lCasementHandler is null) { return false; }
        _qCasementFrames.Add(lCasementKind, new QCasementFrame(lCasementOption));
        bool lCasementCompletion = false;
        try
        {
            lCasementHandler(lCasementModel);
            lCasementCompletion = true;
        }
        finally
        {
            if (lCasementOption.QCasementModalState || !lCasementCompletion) { QCasementFrameDetach(lCasementKind); }
        }

        return true;
    }

    public void QCasementFrameHook(
        QCasementKind lCasementKind, Action lCasementActivateAction, Action lCasementCloseAction)
    {
        if (!_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFrame)) { return; }
        (lCasementFrame.QCasementActivateHandler, lCasementFrame.QCasementCloseHandler) =
            (lCasementActivateAction, lCasementCloseAction);
    }

    public void QCasementFrameAttach(QCasementKind lCasementKind, object? lCasementSource, string lCasementMode)
    {
        nint lCasementPointer = _lCasementPlatform.LCasementHandleRead(lCasementSource);
        if (!_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFrame)
            || lCasementPointer == 0)
        { return; }

        lCasementFrame.QCasementFramePointer = lCasementPointer;
        if (lCasementFrame.QCasementFrameFloat is { } lCasementFloat)
        { QCasementFloatCommit(lCasementPointer, lCasementFloat); }
        else if (_qCasementOwner != 0) { _lCasementPlatform.LCasementOwnerSet(lCasementPointer, _qCasementOwner); }

        if (lCasementMode != "NoResize")
        { lCasementFrame.QCasementFrameLimit = _lCasementRigging.LRiggingEntranceHook(lCasementPointer); }
        if (lCasementFrame.QCasementFrameOption.QCasementTintState)
        {
            QCasementTintApply(lCasementPointer);
            lCasementFrame.QCasementFrameTint = true;
        }
    }

    public void QCasementFramePrepare(
        QCasementKind lCasementKind, string lCasementSizeMode,
        double lCasementMinimumWidth, double lCasementMinimumHeight,
        Action<double, double> lCasementSizeAction, Action<double, double> lCasementOriginAction)
    {
        if (_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFrame)
            && lCasementFrame.QCasementFrameOption.QCasementPlacementTarget is { } lCasementTarget
            && QCasementPlacementRestore(_qCasementOwner, lCasementTarget,
                lCasementSizeMode == "Manual" && !lCasementFrame.QCasementFrameOption.QCasementClampState,
                lCasementMinimumWidth, lCasementMinimumHeight, lCasementSizeAction, lCasementOriginAction))
        { lCasementFrame.QCasementRestoreState = true; }
    }

    public void QCasementFrameLoad(
        QCasementKind lCasementKind, QCasementMetric lCasementMetric,
        Action<double> lCasementClampAction, Action lCasementFocusAction)
    {
        if (!_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFrame)) { return; }
        lCasementFrame.QCasementLoadState = true;
        QCasementOption lCasementOption = lCasementFrame.QCasementFrameOption;
        if (lCasementOption.QCasementClampState)
        {
            LGeodesyTarget lCasementLimit = _lCasementGeodesy.LGeodesyEntranceRestore(
                lCasementFrame.QCasementFramePointer != 0 ? lCasementFrame.QCasementFramePointer : _qCasementOwner,
                (double?)null, (double?)null, 0, double.MaxValue, 0, lCasementMetric.QCasementMinimumHeight);
            lCasementClampAction(double.IsFinite(lCasementMetric.QCasementMaximumHeight)
                ? Math.Min(lCasementMetric.QCasementMaximumHeight, lCasementLimit.LGeodesyTargetHeight)
                : lCasementLimit.LGeodesyTargetHeight);
        }
        else if (!lCasementFrame.QCasementRestoreState)
        {
            QCasementBoundsAdjust(lCasementFrame.QCasementFramePointer, lCasementMetric, lCasementOption);
        }
        if (lCasementMetric.QCasementMetricFocus is null) { lCasementFocusAction(); }
    }

    public void QCasementFrameSave(QCasementKind lCasementKind)
    {
        if (_qCasementFrames.TryGetValue(lCasementKind, out QCasementFrame? lCasementFrame)
            && lCasementFrame.QCasementLoadState
            && lCasementFrame.QCasementFrameOption.QCasementPlacementTarget is { } lCasementTarget)
        { QCasementPlacementSave(lCasementFrame.QCasementFramePointer, lCasementTarget); }
    }
    public void QCasementFrameDetach(QCasementKind lCasementKind)
    {
        if (!_qCasementFrames.Remove(lCasementKind, out QCasementFrame? lCasementFrame)) { return; }
        QCasementHandleRelease(lCasementFrame.QCasementFramePointer,
            lCasementFrame.QCasementFrameLimit, lCasementFrame.QCasementFrameTint);
        lCasementFrame.QCasementFrameOption.QCasementCloseHandler?.Invoke();
    }

    private bool QCasementPlacementRestore(
        nint lCasementAnchor, LCellarWindow lCasementTarget, bool lCasementSizeFlag,
        double lCasementMinimumWidth, double lCasementMinimumHeight,
        Action<double, double> lCasementSizeAction, Action<double, double> lCasementOriginAction)
    {
        if (_lCasementCellar.LCellarEntranceRead(lCasementTarget) is not
            { LCellarLookupFinding: LCellarFinding.LCellarFindingFound, LCellarLookupEntry: { } lCasementPlacement })
        { return false; }
        LGeodesyTarget lCasementBounds = _lCasementGeodesy.LGeodesyEntranceRestore(
            lCasementAnchor, lCasementPlacement.LCellarPlacementAbscissa,
            lCasementPlacement.LCellarPlacementOrdinate, lCasementPlacement.LCellarPlacementWidth,
            lCasementPlacement.LCellarPlacementHeight, lCasementMinimumWidth, lCasementMinimumHeight);
        if (lCasementSizeFlag)
        { lCasementSizeAction(lCasementBounds.LGeodesyTargetWidth, lCasementBounds.LGeodesyTargetHeight); }
        if (lCasementBounds.LGeodesyTargetAbscissa is not { } lCasementAbscissa
            || lCasementBounds.LGeodesyTargetOrdinate is not { } lCasementOrdinate)
        { return false; }
        lCasementOriginAction(lCasementAbscissa, lCasementOrdinate);
        return true;
    }

    private void QCasementPlacementSave(nint lCasementPointer, LCellarWindow lCasementTarget)
    {
        if (lCasementPointer != 0 && _lCasementPlatform.LCasementRestoreRead(lCasementPointer) is { } lCasementArea)
        {
            _ = _lCasementCellar.LCellarEntranceSave(new LCellarPlacement(
                lCasementTarget, lCasementArea.LCasementBoundsAbscissa, lCasementArea.LCasementBoundsOrdinate,
                lCasementArea.LCasementBoundsWidth, lCasementArea.LCasementBoundsHeight));
        }
    }

    private void QCasementHandleRelease(nint lCasementPointer, bool lCasementLimit, bool lCasementTint)
    {
        if (lCasementPointer == 0) { return; }
        if (lCasementLimit) { _ = _lCasementRigging.LRiggingEntranceRelease(lCasementPointer); }
        if (lCasementTint) { _ = _lCasementLacquer.LLacquerEntranceRelease(lCasementPointer); }
    }

    private void QCasementBoundsAdjust(
        nint lCasementPointer, QCasementMetric lCasementMetric, QCasementOption lCasementOption)
    {
        if (_lCasementPlatform.LCasementBoundsRead(lCasementPointer) is not { } lCasementCurrent) { return; }
        double lCasementWidth = lCasementCurrent.LCasementBoundsWidth;
        double lCasementHeight = lCasementCurrent.LCasementBoundsHeight;
        double lCasementAbscissa = lCasementCurrent.LCasementBoundsAbscissa;
        double lCasementOrdinate = lCasementCurrent.LCasementBoundsOrdinate;
        if (lCasementOption.QCasementCenterState && _qCasementOwner != 0
            && (_lCasementPlatform.LCasementMinimizedCheck(_qCasementOwner)
                ? _lCasementPlatform.LCasementRestoreRead(_qCasementOwner)
                : _lCasementPlatform.LCasementBoundsRead(_qCasementOwner)) is { } lCasementOwnerBounds)
        {
            lCasementAbscissa = lCasementOwnerBounds.LCasementBoundsAbscissa
                + ((lCasementOwnerBounds.LCasementBoundsWidth - lCasementWidth) * 0.5d);
            lCasementOrdinate = lCasementOwnerBounds.LCasementBoundsOrdinate
                + ((lCasementOwnerBounds.LCasementBoundsHeight - lCasementHeight) * 0.5d);
        }
        LGeodesyBounds lCasementBounds = new(lCasementAbscissa, lCasementOrdinate, lCasementWidth, lCasementHeight);
        LGeodesyBounds lCasementResult = _lCasementGeodesy.LGeodesyEntranceRestore(
            lCasementPointer, lCasementBounds, lCasementBounds,
            lCasementMetric.QCasementMinimumWidth, lCasementMetric.QCasementMinimumHeight,
            lCasementMetric.QCasementMaximumWidth, lCasementMetric.QCasementMaximumHeight);
        if (_lCasementGeodesy.LGeodesyEntranceValidate(lCasementResult))
        {
            _lCasementPlatform.LCasementBoundsSet(
                lCasementPointer, lCasementResult.LGeodesyBoundsAbscissa, lCasementResult.LGeodesyBoundsOrdinate,
                lCasementResult.LGeodesyBoundsWidth, lCasementResult.LGeodesyBoundsHeight);
        }
    }

    private void QCasementFloatCommit(nint lCasementPointer, QCasementFloat lCasementFloat)
    {
        if (lCasementFloat == QCasementFloat.QCasementFloatConcealment)
        {
            _lCasementPlatform.LCasementTopmostSet(lCasementPointer, false);
            _lCasementPlatform.LCasementOwnerSet(lCasementPointer, 0);
        }
        else if (lCasementFloat == QCasementFloat.QCasementFloatTop)
        {
            _lCasementPlatform.LCasementOwnerSet(lCasementPointer, 0);
            _lCasementPlatform.LCasementTopmostSet(lCasementPointer, true);
        }
        else
        {
            _lCasementPlatform.LCasementTopmostSet(lCasementPointer, false);
            if (_qCasementOwner != 0) { _lCasementPlatform.LCasementOwnerSet(lCasementPointer, _qCasementOwner); }
        }
    }

    private void QCasementTintApply(nint lCasementPointer)
    {
        _ = _lCasementLacquer.LLacquerEntranceHook(
            lCasementPointer, [new LLacquerAnswer(LLacquerMessage.LLacquerMessageErasure, 1)]);
        _ = _lCasementLacquer.LLacquerEntranceLoad(lCasementPointer, 0);
        _ = _lCasementLacquer.LLacquerEntranceApply(lCasementPointer, new LLacquerCaption(
            LLacquerCorner.LLacquerCornerRounding, QCasementCaptionRed,
            QCasementCaptionGreen, QCasementCaptionBlue));
    }

    private Action<object>? QCasementHandlerRead(QCasementKind lCasementKind) => lCasementKind switch
    {
        QCasementKind.QCasementAboutFrame => QCasementAboutAlteration,
        QCasementKind.QCasementDiagnosticFrame => QCasementDiagnosticAlteration,
        QCasementKind.QCasementPromptFrame => QCasementPromptAlteration,
        QCasementKind.QCasementJournalFrame => QCasementJournalAlteration,
        QCasementKind.QCasementChordFrame => QCasementChordAlteration,
        QCasementKind.QCasementOptionFrame => QCasementOptionAlteration,
        QCasementKind.QCasementEncodingFrame => QCasementEncodingAlteration,
        QCasementKind.QCasementResultFrame => QCasementResultAlteration,
        QCasementKind.QCasementMonitorFrame => QCasementMonitorAlteration,
        QCasementKind.QCasementPreviewFrame => QCasementPreviewAlteration,
        _ => null,
    };
}
