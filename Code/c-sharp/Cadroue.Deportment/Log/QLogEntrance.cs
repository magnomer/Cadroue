using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QLogEntrance : ObservableObject
{
    private const int QLogPollInterval = 200;

    private readonly LDiaryEntrance _lLogDiary;
    private readonly QCasementEntrance _qLogCasement;
    private readonly LClockEntrance _lLogClock;
    private readonly LDoormanEntrance _lLogDoorman;
    private readonly QMissiveEntrance _qLogMissive;
    private readonly Func<string, string> _qLogPhrase;
    private readonly QIgnitionFaultReader _qLogFault;
    private readonly List<QLogRow> _qLogEntries = [];
    private readonly HashSet<QLogKind> _qLogSelection = [];
    private Action? _qLogTimer;
    private Action<object>? _qLogScrollAction;
    private ulong _qLogSequence;
    private int _qLogCounter;
    private bool _qLogCurrentFlag = true;
    private bool _qLogFollowFlag = true;
    private string _qLogSelectedPath = string.Empty;
    private int _qLogFileIndex;
    private bool _qLogListingFlag;
    private bool _qLogDropState;
    private bool _qLogVerboseState;

    [ObservableProperty] private string _qLogTitle = string.Empty;
    [ObservableProperty] private string _qLogOpenLabel = string.Empty;
    [ObservableProperty] private string _qLogCopyLabel = string.Empty;
    [ObservableProperty] private string _qLogVerboseLabel = string.Empty;
    [ObservableProperty] private string _qLogVerboseHint = string.Empty;
    [ObservableProperty] private string _qLogCategoryCaption = string.Empty;
    [ObservableProperty] private bool _qLogFilterState = true;
    [ObservableProperty] private bool _qLogSheetState;

    private QLogEntrance(
        LDiaryEntrance lLogDiary, QCasementEntrance lLogCasement, LClockEntrance lLogClock,
        LDoormanEntrance lLogDoorman, QMissiveEntrance qLogMissive,
        Func<string, string> qLogPhrase, QIgnitionFaultReader qLogFault)
    {
        (_lLogDiary, _qLogCasement, _lLogClock, _lLogDoorman, _qLogMissive, _qLogPhrase, _qLogFault) =
            (lLogDiary, lLogCasement, lLogClock, lLogDoorman, qLogMissive, qLogPhrase, qLogFault);
        QLogOpenAction = new RelayCommand(QLogFolderOpen);
        QLogCopyAction = new RelayCommand(QLogContentCopy);
        QLogEscapeAction = new RelayCommand(QLogEscapeRun);
        QLogCloseAction = new RelayCommand(QLogEntranceClose);
        QLogCategoryAction = new RelayCommand<QLogCategory>(QLogCategoryToggle);
        QLogDetailAction = new RelayCommand<QLogRow>(QLogDetailToggle);
    }

    public ObservableCollection<QLogRow> QLogRowList { get; } = [];
    public ObservableCollection<QLogFile> QLogFileList { get; } = [];
    public ObservableCollection<QLogCategory> QLogCategoryList { get; } = [];
    public IRelayCommand QLogOpenAction { get; }
    public IRelayCommand QLogCopyAction { get; }
    public IRelayCommand QLogEscapeAction { get; }
    public IRelayCommand QLogCloseAction { get; }
    public IRelayCommand<QLogCategory> QLogCategoryAction { get; }
    public IRelayCommand<QLogRow> QLogDetailAction { get; }

    public int QLogFileIndex
    {
        get => _qLogFileIndex;
        set { if (!_qLogListingFlag && _qLogFileIndex != value) { QLogFileLoad(value); } }
    }

    public bool QLogDropState
    {
        get => _qLogDropState;
        set { if (SetProperty(ref _qLogDropState, value) && value) { QLogFilesUpdate(false); } }
    }

    public bool QLogVerboseState
    {
        get => _qLogVerboseState;
        set { if (SetProperty(ref _qLogVerboseState, value)) { QLogVerboseApply(value); } }
    }

    public static QLogEntrance QLogEntranceCreate(
        LDiaryEntrance lLogDiary, QCasementEntrance lLogCasement, LClockEntrance lLogClock,
        LDoormanEntrance lLogDoorman, QMissiveEntrance qLogMissive,
        Func<string, string> qLogPhrase, QIgnitionFaultReader qLogFault) =>
        new(lLogDiary, lLogCasement, lLogClock, lLogDoorman, qLogMissive, qLogPhrase, qLogFault);

    public void QLogEntranceShow()
    {
        if (_qLogCasement.QCasementEntranceCheck(QCasementKind.QCasementJournalFrame))
        {
            _ = _qLogCasement.QCasementEntranceShow(
                QCasementKind.QCasementJournalFrame, this, new QCasementOption());
            return;
        }

        (_qLogCurrentFlag, _qLogFollowFlag, _qLogSequence, _qLogCounter, _qLogSelectedPath) =
            (true, true, 0, 0, string.Empty);
        (QLogSheetState, QLogDropState) = (false, false);
        QLogCaptionApply();
        QLogCategoryBuild();
        QLogVerboseSync();

        if (_qLogCasement.QCasementEntranceShow(
                QCasementKind.QCasementJournalFrame, this,
                new QCasementOption(
                    QCasementModalState: false, QCasementTintState: true,
                    QCasementPlacementTarget: LCellarWindow.LCellarJournalFrame,
                    QCasementCenterState: true, QCasementCloseHandler: QLogDialogClear)))
        { QLogFilesUpdate(true); QLogPollStart(); }
    }

    public void QLogEntranceClose()
    {
        _qLogCasement.QCasementEntranceClose(QCasementKind.QCasementJournalFrame);
        QLogDialogClear();
    }

    public static void QLogScrollAttach(object? qLogContext, Action<object> qLogScrollAction)
    {
        if (qLogContext is not QLogEntrance qLogTarget) { return; }
        qLogTarget._qLogScrollAction = qLogScrollAction;
        qLogTarget.QLogFeedScroll();
    }
    public static void QLogScrollDetach(object? qLogContext)
    { if (qLogContext is QLogEntrance qLogTarget) { qLogTarget._qLogScrollAction = null; } }
    public static void QLogScrollHandle(object? qLogContext, object? qLogSender, object? qLogSource,
        double qLogExtentDelta, double qLogExtentHeight, double qLogViewportHeight, double qLogVerticalOffset)
    {
        if (qLogContext is not QLogEntrance qLogTarget
            || !ReferenceEquals(qLogSender, qLogSource) || qLogExtentDelta != 0)
        { return; }
        double qLogScrollHeight = Math.Max(0, qLogExtentHeight - qLogViewportHeight);
        qLogTarget._qLogFollowFlag = qLogScrollHeight - qLogVerticalOffset <= QLogView.QLogRowHeight;
    }

    private void QLogCaptionApply()
    {
        QLogTitle = _qLogPhrase("Log.Window.Title");
        QLogOpenLabel = _qLogPhrase("Log.Button.Open");
        QLogCopyLabel = _qLogPhrase("Log.Button.Copy");
        QLogVerboseLabel = _qLogPhrase("Log.Verbose.Label");
        QLogVerboseHint = _qLogPhrase("Log.Verbose.Tooltip");
        QLogCategoryUpdate();
    }

    private void QLogCategoryBuild()
    {
        QLogCategoryList.Clear();
        foreach ((QLogKind qLogKind, string qLogPhraseKey) in QLogView.QLogCategoriesRead())
        {
            QLogCategoryList.Add(new QLogCategory(
                qLogKind, _qLogPhrase(qLogPhraseKey), _qLogSelection.Contains(qLogKind)));
        }
    }

    private void QLogCategoryToggle(QLogCategory qLogCategory)
    {
        bool qLogSelectedFlag = !_qLogSelection.Contains(qLogCategory.QLogCategoryKind);
        if (qLogSelectedFlag) { _ = _qLogSelection.Add(qLogCategory.QLogCategoryKind); }
        else { _ = _qLogSelection.Remove(qLogCategory.QLogCategoryKind); }

        int qLogIndex = 0;
        foreach (QLogCategory qLogItem in QLogCategoryList)
        {
            if (qLogItem.QLogCategoryKind == qLogCategory.QLogCategoryKind)
            {
                QLogCategoryList.RemoveAt(qLogIndex);
                QLogCategoryList.Insert(qLogIndex, qLogCategory with { QLogCategoryState = qLogSelectedFlag });
                break;
            }

            qLogIndex++;
        }

        QLogCategoryUpdate();
        QLogFeedRebuild();
    }

    private void QLogCategoryUpdate()
    {
        int qLogCategoryCount = QLogView.QLogCategoriesRead().Count;
        QLogFilterState = _qLogSelection.Count == 0 || _qLogSelection.Count == qLogCategoryCount;
        QLogCategoryCaption = QLogView.QLogCaptionBuild(_qLogSelection, _qLogPhrase);
    }

    private void QLogDetailToggle(QLogRow qLogRow)
    {
        if (!qLogRow.QLogDetailState) { return; }
        QLogRow qLogReplacement = QLogView.QLogRowToggle(qLogRow, _qLogPhrase);
        int qLogEntryIndex = _qLogEntries.FindIndex(qLogItem => qLogItem.QLogRowNumber == qLogRow.QLogRowNumber);
        if (qLogEntryIndex >= 0)
        {
            _qLogEntries.RemoveAt(qLogEntryIndex);
            _qLogEntries.Insert(qLogEntryIndex, qLogReplacement);
        }

        int qLogRowIndex = 0;
        foreach (QLogRow qLogItem in QLogRowList)
        {
            if (qLogItem.QLogRowNumber == qLogRow.QLogRowNumber)
            {
                QLogRowList.RemoveAt(qLogRowIndex);
                QLogRowList.Insert(qLogRowIndex, qLogReplacement);
                break;
            }

            qLogRowIndex++;
        }
    }

    private void QLogEscapeRun()
    {
        if (QLogSheetState) { QLogSheetState = false; return; }
        _qLogCasement.QCasementEntranceClose(QCasementKind.QCasementJournalFrame);
    }

    private void QLogFilesUpdate(bool qLogSelectCurrent)
    {
        LDiaryFilesReply qLogReply = _lLogDiary.LDiaryFilesRead();
        bool qLogSuccess = qLogReply.LDiaryVerdict == LDiaryVerdict.LDiaryAcceptance;
        List<QLogFile> qLogItems = QLogView.QLogFilesBuild(qLogSuccess ? qLogReply.LDiaryFileList : [], _qLogPhrase);
        int qLogTargetIndex = qLogSelectCurrent ? 0 : QLogView.QLogIndexFind(qLogItems, _qLogSelectedPath);
        _qLogListingFlag = true;
        try
        {
            QLogFileList.Clear();
            foreach (QLogFile qLogItem in qLogItems) { QLogFileList.Add(qLogItem); }
            if (qLogSelectCurrent || qLogTargetIndex < 0) { QLogFileLoad(0); }
            else { QLogIndexSync(qLogTargetIndex); }
        }
        finally { _qLogListingFlag = false; }

        if (!qLogSuccess) { QLogFaultShow("Log.Error.List", qLogReply.LDiaryDetail); }
    }

    private void QLogFileLoad(int qLogIndex)
    {
        if (QLogFileList.ElementAtOrDefault(qLogIndex) is not { QLogFileLabel: not null } qLogFile) { return; }

        if (qLogFile.QLogCurrentState)
        {
            (_qLogCurrentFlag, _qLogSelectedPath, _qLogSequence) = (true, qLogFile.QLogFilePath, 0);
            _qLogEntries.Clear();
            foreach (LDiaryRow qLogRow in _lLogDiary.LDiaryEntriesRead(0, QLogView.QLogRowMaximum))
            {
                _qLogEntries.Add(QLogView.QLogRowCreate(++_qLogCounter, qLogRow, _qLogPhrase, _qLogFault));
                if (qLogRow.LDiaryRowSequence > _qLogSequence) { _qLogSequence = qLogRow.LDiaryRowSequence; }
            }
        }
        else
        {
            LDiaryContentReply qLogReply = _lLogDiary.LDiaryFileRead(qLogFile.QLogFilePath);
            if (qLogReply.LDiaryVerdict != LDiaryVerdict.LDiaryAcceptance)
            {
                OnPropertyChanged(nameof(QLogFileIndex));
                QLogFaultShow("Log.Error.Read", qLogReply.LDiaryDetail);
                return;
            }

            (_qLogCurrentFlag, _qLogSelectedPath, _qLogSequence) = (false, qLogFile.QLogFilePath, 0);
            _qLogEntries.Clear();
            _qLogEntries.AddRange(QLogView.QLogContentParse(qLogReply.LDiaryContent, ref _qLogCounter, _qLogPhrase));
            if (_qLogEntries.Count > QLogView.QLogRowMaximum)
            { _qLogEntries.RemoveRange(0, _qLogEntries.Count - QLogView.QLogRowMaximum); }
        }

        QLogIndexSync(qLogIndex);
        QLogFeedRebuild();
    }

    private void QLogFeedRebuild()
    {
        QLogRowList.Clear();
        foreach (QLogRow qLogEntry in _qLogEntries)
        {
            if (_qLogSelection.Count > 0 && !_qLogSelection.Contains(qLogEntry.QLogRowKind)) { continue; }
            QLogRowList.Add(qLogEntry);
        }

        QLogFeedScroll();
    }

    private void QLogFeedScroll()
    {
        if (_qLogFollowFlag && QLogRowList.LastOrDefault() is { } qLogTail)
        { _qLogScrollAction?.Invoke(qLogTail); }
    }

    private void QLogPollStart()
    {
        QLogTimerClear();
        _qLogTimer = _lLogClock.LClockEntranceStart(
            new LClockSpan(TimeSpan.FromMilliseconds(QLogPollInterval)), QLogPollRun);
    }

    private void QLogPollRun()
    {
        _qLogTimer = null;
        if (!_qLogCasement.QCasementEntranceCheck(QCasementKind.QCasementJournalFrame)) { return; }

        if (_qLogCurrentFlag)
        {
            LDiaryRow[] qLogBatch = _lLogDiary.LDiaryEntriesRead(_qLogSequence, QLogView.QLogRowMaximum);
            if (qLogBatch.Length > 0)
            {
                bool qLogAppendFlag = false;
                foreach (LDiaryRow qLogRow in qLogBatch)
                {
                    if (qLogRow.LDiaryRowSequence <= _qLogSequence) { continue; }
                    _qLogSequence = qLogRow.LDiaryRowSequence;
                    QLogRow qLogEntry = QLogView.QLogRowCreate(++_qLogCounter, qLogRow, _qLogPhrase, _qLogFault);
                    _qLogEntries.Add(qLogEntry);
                    if (_qLogSelection.Count == 0 || _qLogSelection.Contains(qLogEntry.QLogRowKind))
                    {
                        QLogRowList.Add(qLogEntry);
                        qLogAppendFlag = true;
                    }
                }

                QLogView.QLogExcessRemove(_qLogEntries, QLogRowList);
                if (qLogAppendFlag) { QLogFeedScroll(); }
            }
        }

        QLogPollStart();
    }

    private void QLogTimerClear()
    {
        _qLogTimer?.Invoke();
        _qLogTimer = null;
    }

    private void QLogIndexSync(int qLogIndex)
    {
        _qLogFileIndex = qLogIndex;
        OnPropertyChanged(nameof(QLogFileIndex));
    }

    private void QLogVerboseSync()
    {
        bool qLogVerboseState = _lLogDiary.LDiaryVerbosityRead();
        if (_qLogVerboseState == qLogVerboseState) { return; }
        _qLogVerboseState = qLogVerboseState;
        OnPropertyChanged(nameof(QLogVerboseState));
    }

    private void QLogVerboseApply(bool qLogVerboseFlag)
    {
        if (_lLogDiary.LDiaryVerbositySet(qLogVerboseFlag).LDiaryVerdict != LDiaryVerdict.LDiaryAcceptance)
        { QLogVerboseSync(); }
    }

    private void QLogFolderOpen()
    {
        LDoormanReply qLogReply = _lLogDoorman.LDoormanEntranceShow(_qLogSelectedPath, _lLogDiary.LDiaryFolderRead());
        if (!qLogReply.LDoormanReplySuccess) { QLogFaultShow("Log.Error.Open", qLogReply.LDoormanReplyFault); }
    }

    private void QLogContentCopy()
    {
        string qLogBody;
        if (_qLogCurrentFlag)
        { qLogBody = QLogView.QLogEntriesFormat(_qLogEntries); }
        else
        {
            LDiaryContentReply qLogReply = _lLogDiary.LDiaryFileRead(_qLogSelectedPath);
            if (qLogReply.LDiaryVerdict != LDiaryVerdict.LDiaryAcceptance)
            { QLogFaultShow("Log.Error.Read", qLogReply.LDiaryDetail); return; }
            qLogBody = qLogReply.LDiaryContent;
        }

        LDoormanReply qLogCopyReply = _lLogDoorman.LDoormanEntranceCopy(qLogBody);
        if (!qLogCopyReply.LDoormanReplySuccess) { QLogFaultShow("Log.Error.Copy", qLogCopyReply.LDoormanReplyFault); }
    }

    private void QLogFaultShow(string qLogPhraseKey, string qLogDetail)
    {
        if (!_qLogCasement.QCasementEntranceCheck(QCasementKind.QCasementJournalFrame)) { return; }
        _ = _qLogMissive.QMissiveEntranceShow(
            _qLogPhrase("Log.Window.Title"),
            string.Format(_qLogPhrase(qLogPhraseKey), qLogDetail));
    }

    private void QLogDialogClear()
    {
        QLogTimerClear();
        _qLogEntries.Clear();
        QLogRowList.Clear();
        QLogFileList.Clear();
        QLogCategoryList.Clear();
        (_qLogSequence, _qLogCounter, _qLogScrollAction, _qLogFollowFlag) = (0, 0, null, true);
        (QLogSheetState, QLogDropState) = (false, false);
    }
}
