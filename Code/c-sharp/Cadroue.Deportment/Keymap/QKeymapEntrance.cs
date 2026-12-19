using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QKeymapEntrance : ObservableObject
{
    private readonly LConcordanceEntrance _lKeymapReception;
    private readonly QCasementEntrance _qKeymapCasement;
    private readonly QMissiveEntrance _qKeymapMissive;
    private readonly Func<string, string> _qKeymapPhrase;
    private readonly Action? _qKeymapCommitAction;
    private readonly HashSet<object> _qKeymapFocusPool = [];
    private readonly HashSet<object> _qKeymapDropPool = [];
    private QKeymapRouter? _qKeymapRouter;
    private QKeymapRow? _qKeymapActiveRow;
    private bool _qKeymapOpenFlag;
    private bool _qKeymapCommitStatus;
    private int _qKeymapSheetIndex;

    [ObservableProperty] private string _qKeymapTitle = string.Empty;
    [ObservableProperty] private string _qKeymapGlobalLabel = string.Empty;
    [ObservableProperty] private string _qKeymapTabLabel = string.Empty;
    [ObservableProperty] private string _qKeymapPlaybackLabel = string.Empty;
    [ObservableProperty] private string _qKeymapSplitLabel = string.Empty;
    [ObservableProperty] private string _qKeymapNoticeLabel = string.Empty;
    [ObservableProperty] private string _qKeymapResetLabel = string.Empty;
    [ObservableProperty] private string _qKeymapApplyLabel = string.Empty;
    [ObservableProperty] private string _qKeymapSaveLabel = string.Empty;
    [ObservableProperty] private string _qKeymapCancelLabel = string.Empty;
    [ObservableProperty] private string _qKeymapStatusMessage = string.Empty;
    [ObservableProperty] private bool _qKeymapStatusState;
    [ObservableProperty] private bool _qKeymapGlobalDivider;
    [ObservableProperty] private bool _qKeymapTabDivider;
    [ObservableProperty] private bool _qKeymapPlaybackDivider;

    private QKeymapEntrance(
        LConcordanceEntrance lKeymapReception, QCasementEntrance lKeymapCasement,
        QMissiveEntrance qKeymapMissive, Func<string, string> qKeymapPhrase, Action? qKeymapCommitAction)
    {
        _qKeymapMissive = qKeymapMissive;
        (_lKeymapReception, _qKeymapCasement, _qKeymapPhrase, _qKeymapCommitAction) =
            (lKeymapReception, lKeymapCasement, qKeymapPhrase, qKeymapCommitAction);
        QKeymapCaptureAction = new RelayCommand<QKeymapRow>(QKeymapChordStart);
        QKeymapResetAction = new RelayCommand(QKeymapDefaultRun);
        QKeymapApplyAction = new RelayCommand(() => QKeymapCommitRun(false));
        QKeymapSaveAction = new RelayCommand(() => QKeymapCommitRun(true));
        QKeymapCancelAction = new RelayCommand(QKeymapCancelRun);
    }

    public ObservableCollection<QKeymapRow> QKeymapGlobalList { get; } = [];
    public ObservableCollection<QKeymapRow> QKeymapTabList { get; } = [];
    public ObservableCollection<QKeymapRow> QKeymapPlaybackList { get; } = [];
    public ObservableCollection<QKeymapRow> QKeymapSplitList { get; } = [];
    public IRelayCommand<QKeymapRow> QKeymapCaptureAction { get; }
    public IRelayCommand QKeymapResetAction { get; }
    public IRelayCommand QKeymapApplyAction { get; }
    public IRelayCommand QKeymapSaveAction { get; }
    public IRelayCommand QKeymapCancelAction { get; }

    public int QKeymapSheetIndex
    {
        get => _qKeymapSheetIndex;
        set
        {
            if (SetProperty(ref _qKeymapSheetIndex, value))
            {
                QKeymapChordCancel();
                QKeymapDividerUpdate();
            }
        }
    }

    public static QKeymapEntrance QKeymapEntranceCreate(
        LConcordanceEntrance lKeymapReception, QCasementEntrance lKeymapCasement,
        QMissiveEntrance qKeymapMissive, Func<string, string> qKeymapPhrase, Action? qKeymapCommitAction = null) =>
        new(lKeymapReception, lKeymapCasement, qKeymapMissive, qKeymapPhrase, qKeymapCommitAction);

    public Action QKeymapRouterAttach(QKeymapActionMap qKeymapActionMap)
    {
        QKeymapRouter qKeymapRouter = QKeymapRouter.QKeymapRouterCreate(
            qKeymapActionMap, _lKeymapReception.LConcordanceSnapshotRead());
        _qKeymapRouter = qKeymapRouter;
        return () =>
        {
            if (ReferenceEquals(_qKeymapRouter, qKeymapRouter))
            {
                _qKeymapRouter = null;
            }
        };
    }

    public void QKeymapFocusAdd(object? qKeymapSender)
    {
        if (qKeymapSender is not null) { _ = _qKeymapFocusPool.Add(qKeymapSender); }
    }

    public void QKeymapFocusRemove(object? qKeymapSender)
    {
        if (qKeymapSender is not null) { _ = _qKeymapFocusPool.Remove(qKeymapSender); }
    }

    public void QKeymapDropAdd(object? qKeymapSender)
    {
        if (qKeymapSender is not null) { _ = _qKeymapDropPool.Add(qKeymapSender); }
    }

    public void QKeymapDropRemove(object? qKeymapSender)
    {
        if (qKeymapSender is not null) { _ = _qKeymapDropPool.Remove(qKeymapSender); }
    }

    public void QKeymapFocusClear(object? qKeymapSender)
    {
        if (qKeymapSender is not null)
        {
            _ = _qKeymapFocusPool.Remove(qKeymapSender);
            _ = _qKeymapDropPool.Remove(qKeymapSender);
        }
    }

    public void QKeymapKeyHandle(
        bool qKeymapHandledFlag, bool qKeymapRepeat, bool qKeymapActiveFlag, bool qKeymapInputFlag,
        string qKeymapKey, string qKeymapSystemKey, string qKeymapModifiers, Action qKeymapHandleAction)
    {
        if (qKeymapHandledFlag || qKeymapRepeat || !qKeymapActiveFlag
            || qKeymapInputFlag || _qKeymapFocusPool.Count > 0 || _qKeymapDropPool.Count > 0
            || _qKeymapRouter is not { } qKeymapRouter)
        {
            return;
        }

        string qKeymapGesture = QKeymapView.QKeymapGestureFormat(
            QKeymapView.QKeymapKeyResolve(qKeymapKey, qKeymapSystemKey), qKeymapModifiers);
        if (qKeymapGesture.Length > 0 && qKeymapRouter.QKeymapRouterHandle(qKeymapGesture))
        {
            qKeymapHandleAction();
        }
    }

    public static void QKeymapCaptureHandle(
        object? qKeymapContext, string qKeymapKey, string qKeymapSystemKey, string qKeymapModifiers,
        Action qKeymapHandleAction)
    {
        if (qKeymapContext is not QKeymapEntrance qKeymapTarget || !qKeymapTarget._qKeymapOpenFlag)
        {
            return;
        }

        string qKeymapName = QKeymapView.QKeymapKeyResolve(qKeymapKey, qKeymapSystemKey);
        if (qKeymapTarget._qKeymapActiveRow is { } qKeymapActiveRow)
        {
            if (qKeymapName == "Escape")
            {
                qKeymapTarget.QKeymapChordCancel();
                qKeymapHandleAction();
                return;
            }

            if (qKeymapName is "Return" or "Enter")
            {
                qKeymapTarget.QKeymapChordCommit(qKeymapActiveRow);
                qKeymapHandleAction();
                return;
            }

            string qKeymapGesture = QKeymapView.QKeymapGestureFormat(qKeymapName, qKeymapModifiers);
            if (qKeymapGesture.Length > 0)
            {
                qKeymapActiveRow.QKeymapRowCandidate = qKeymapGesture;
                qKeymapActiveRow.QKeymapRowCaption = QKeymapView.QKeymapRowFormat(
                    qKeymapActiveRow.QKeymapRowGesture, qKeymapGesture, true, qKeymapTarget._qKeymapPhrase);
            }

            qKeymapHandleAction();
            return;
        }

        if (qKeymapName == "Escape")
        {
            qKeymapTarget.QKeymapCancelRun();
            qKeymapHandleAction();
        }
    }

    public static void QKeymapBlurHandle(object? qKeymapContext)
    {
        if (qKeymapContext is QKeymapEntrance qKeymapTarget) { qKeymapTarget.QKeymapChordCancel(); }
    }

    public void QKeymapEntranceShow()
    {
        if (_qKeymapCasement.QCasementEntranceCheck(QCasementKind.QCasementChordFrame))
        {
            _ = _qKeymapCasement.QCasementEntranceShow(
                QCasementKind.QCasementChordFrame, this, new QCasementOption());
            return;
        }

        LConcordanceReply lKeymapReply = _lKeymapReception.LConcordanceCourseStart();
        if (lKeymapReply.LConcordanceVerdict
            is not (LConcordanceVerdict.LConcordanceAcceptance or LConcordanceVerdict.LConcordanceStasis))
        {
            var lKeymapMessage = lKeymapReply.LConcordanceVerdict == LConcordanceVerdict.LConcordanceRefusalCorruption
                ? _qKeymapPhrase("Chrome.Shortcuts.Corrupt")
                : string.Format(_qKeymapPhrase("Chrome.Shortcuts.ReadFailed"), lKeymapReply.LConcordanceDetail);
            _ = _qKeymapMissive.QMissiveEntranceShow(_qKeymapPhrase("Chrome.Shortcuts.Title"), lKeymapMessage);
            return;
        }
        LConcordanceListReply lKeymapDraft = _lKeymapReception.LConcordanceDraftRead();
        (_qKeymapCommitStatus, _qKeymapActiveRow, _qKeymapOpenFlag) = (false, null, true);
        QKeymapStatusSet(null);
        QKeymapSheetIndex = 0;
        QKeymapDividerUpdate();
        QKeymapCaptionApply();
        QKeymapRowLoad(lKeymapDraft.LConcordanceList);

        if (!_qKeymapCasement.QCasementEntranceShow(
                QCasementKind.QCasementChordFrame,
                this,
                new QCasementOption(
                    QCasementModalState: false,
                    QCasementTintState: true,
                    QCasementPlacementTarget: LCellarWindow.LCellarChordFrame,
                    QCasementCenterState: true,
                    QCasementCloseHandler: QKeymapDialogClear)))
        {
            QKeymapDialogClear();
        }
    }

    public void QKeymapEntranceClose()
    {
        _qKeymapCasement.QCasementEntranceClose(QCasementKind.QCasementChordFrame);
        QKeymapDialogClear();
    }

    private void QKeymapCaptionApply()
    {
        QKeymapTitle = QKeymapView.QKeymapPhraseRead(_qKeymapPhrase, "Chrome.Shortcuts.Title", "Shortcuts");
        QKeymapGlobalLabel = QKeymapView.QKeymapPhraseRead(_qKeymapPhrase, "Chrome.Shortcuts.ScopeGlobal", "Global");
        QKeymapTabLabel = QKeymapView.QKeymapPhraseRead(_qKeymapPhrase, "Chrome.Shortcuts.ScopeTab", "Tab");
        QKeymapPlaybackLabel = QKeymapView.QKeymapPhraseRead(
            _qKeymapPhrase, "Chrome.Shortcuts.ScopeFlow", "Timeline & Playback");
        QKeymapSplitLabel = QKeymapView.QKeymapPhraseRead(_qKeymapPhrase, "Chrome.Shortcuts.ScopeSplit", "Split");
        QKeymapNoticeLabel = QKeymapView.QKeymapPhraseRead(
            _qKeymapPhrase,
            "Chrome.Shortcuts.Notice",
            "Click a shortcut button, press a key combination, and press Enter to confirm or Esc to cancel.");
        QKeymapResetLabel = QKeymapView.QKeymapPhraseRead(
            _qKeymapPhrase, "Chrome.Shortcuts.Reset", "Reset to Defaults");
        QKeymapApplyLabel = QKeymapView.QKeymapPhraseRead(_qKeymapPhrase, "Terms.Apply", "Apply");
        QKeymapSaveLabel = QKeymapView.QKeymapPhraseRead(_qKeymapPhrase, "Terms.OK", "OK");
        QKeymapCancelLabel = QKeymapView.QKeymapPhraseRead(_qKeymapPhrase, "Terms.Cancel", "Cancel");
    }

    private void QKeymapDividerUpdate()
    {
        QKeymapGlobalDivider = _qKeymapSheetIndex > 1;
        QKeymapTabDivider = _qKeymapSheetIndex is 0 or 3;
        QKeymapPlaybackDivider = _qKeymapSheetIndex < 2;
    }

    private void QKeymapRowLoad(LConcordanceBinding[] lKeymapList)
    {
        QKeymapGlobalList.Clear();
        QKeymapTabList.Clear();
        QKeymapPlaybackList.Clear();
        QKeymapSplitList.Clear();
        foreach (LConcordanceBinding lKeymapEntry in lKeymapList)
        {
            if (QKeymapView.QKeymapActionRead(lKeymapEntry.LConcordanceCommand, _qKeymapPhrase) is { } lKeymapLabel
                && QKeymapListSelect(lKeymapEntry.LConcordanceScope) is { } lKeymapCollection)
            { lKeymapCollection.Add(QKeymapView.QKeymapRowCreate(lKeymapEntry, lKeymapLabel, _qKeymapPhrase)); }
        }
    }

    private void QKeymapRowSync(LConcordanceBinding[] lKeymapList)
    {
        foreach (LConcordanceBinding lKeymapEntry in lKeymapList)
        {
            if (QKeymapListSelect(lKeymapEntry.LConcordanceScope) is { } lKeymapCollection)
            { QKeymapView.QKeymapRowSync(lKeymapCollection, lKeymapEntry, _qKeymapPhrase); }
        }
    }

    private ObservableCollection<QKeymapRow>? QKeymapListSelect(LConcordanceScope lKeymapScope) => lKeymapScope switch
    {
        LConcordanceScope.LConcordanceGlobalScope => QKeymapGlobalList,
        LConcordanceScope.LConcordanceTabScope => QKeymapTabList,
        LConcordanceScope.LConcordancePlaybackScope => QKeymapPlaybackList,
        LConcordanceScope.LConcordanceDivisionScope => QKeymapSplitList,
        _ => null,
    };

    private void QKeymapChordStart(QKeymapRow? qKeymapRow)
    {
        if (qKeymapRow is null) { return; }
        QKeymapChordCancel();
        qKeymapRow.QKeymapRowCandidate = string.Empty;
        qKeymapRow.QKeymapRowCaption = QKeymapView.QKeymapRowFormat(
            qKeymapRow.QKeymapRowGesture, string.Empty, true, _qKeymapPhrase);
        _qKeymapActiveRow = qKeymapRow;
    }

    private void QKeymapChordCancel()
    {
        if (_qKeymapActiveRow is not { } lKeymapActiveRow) { return; }
        _qKeymapActiveRow = null;
        lKeymapActiveRow.QKeymapRowCandidate = string.Empty;
        lKeymapActiveRow.QKeymapRowCaption = QKeymapView.QKeymapRowFormat(
            lKeymapActiveRow.QKeymapRowGesture, string.Empty, false, _qKeymapPhrase);
    }

    private void QKeymapChordCommit(QKeymapRow qKeymapRow)
    {
        string lKeymapPendingGesture = qKeymapRow.QKeymapRowCandidate;
        QKeymapChordCancel();
        if (lKeymapPendingGesture.Length == 0 || !_qKeymapOpenFlag) { return; }

        QKeymapStatusSet(null);
        QKeymapReplyApply(_lKeymapReception.LConcordanceBindingSet(qKeymapRow.QKeymapRowAction, lKeymapPendingGesture));
    }

    private void QKeymapDefaultRun()
    {
        if (!_qKeymapOpenFlag) { return; }
        QKeymapChordCancel();
        QKeymapStatusSet(null);
        QKeymapReplyApply(_lKeymapReception.LConcordanceDefaultApply());
    }

    private void QKeymapCommitRun(bool lKeymapCloseFlag)
    {
        if (!_qKeymapOpenFlag) { return; }
        QKeymapChordCancel();
        QKeymapStatusSet(null);

        LConcordanceListReply lKeymapReply = _lKeymapReception.LConcordanceCourseCommit();
        if (lKeymapReply.LConcordanceVerdict
            is not (LConcordanceVerdict.LConcordanceAcceptance or LConcordanceVerdict.LConcordanceStasis))
        { QKeymapStatusSet(QKeymapView.QKeymapFaultRead(lKeymapReply.LConcordanceDetail, _qKeymapPhrase)); return; }

        _qKeymapCommitStatus = true;
        _qKeymapCommitAction?.Invoke();
        _qKeymapRouter?.QKeymapRouterSync(_lKeymapReception.LConcordanceSnapshotRead());
        if (lKeymapCloseFlag) { _qKeymapCasement.QCasementEntranceClose(QCasementKind.QCasementChordFrame); }
        if (_qKeymapOpenFlag && lKeymapReply.LConcordancePresence) { QKeymapRowSync(lKeymapReply.LConcordanceList); }
    }

    private void QKeymapReplyApply(LConcordanceListReply lKeymapReply)
    {
        if (lKeymapReply.LConcordancePresence) { QKeymapRowSync(lKeymapReply.LConcordanceList); return; }
        if (lKeymapReply.LConcordanceVerdict
            is not (LConcordanceVerdict.LConcordanceAcceptance or LConcordanceVerdict.LConcordanceStasis))
        { QKeymapStatusSet(QKeymapView.QKeymapFaultRead(lKeymapReply.LConcordanceDetail, _qKeymapPhrase)); }
    }

    private void QKeymapCancelRun()
    {
        if (!_qKeymapOpenFlag) { return; }
        QKeymapChordCancel();
        _qKeymapCommitStatus = false;
        _qKeymapCasement.QCasementEntranceClose(QCasementKind.QCasementChordFrame);
    }

    private void QKeymapStatusSet(string? lKeymapMessage)
    {
        if (string.IsNullOrWhiteSpace(lKeymapMessage))
        { (QKeymapStatusMessage, QKeymapStatusState) = (string.Empty, false); return; }
        (QKeymapStatusMessage, QKeymapStatusState) = (lKeymapMessage, true);
    }

    private void QKeymapDialogClear()
    {
        if (!_qKeymapOpenFlag) { return; }
        _qKeymapOpenFlag = false;
        QKeymapChordCancel();
        QKeymapGlobalList.Clear();
        QKeymapTabList.Clear();
        QKeymapPlaybackList.Clear();
        QKeymapSplitList.Clear();
        QKeymapStatusSet(null);
        if (!_qKeymapCommitStatus) { _ = _lKeymapReception.LConcordanceCourseCancel(); }
        else { _ = _lKeymapReception.LConcordanceCourseClose(); }
    }
}
