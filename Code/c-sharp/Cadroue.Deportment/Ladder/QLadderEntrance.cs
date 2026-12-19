using System.Collections.ObjectModel;
using System.Globalization;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QLadderEntrance : ObservableObject
{
    private readonly LEpisodeEntrance _lLadderEpisode;
    private readonly LNumeralEntrance _lLadderNumeral;
    private readonly Func<string, string> _qLadderPhrase;
    private readonly LRiggingEntrance _lLadderRigging;
    private bool _qLadderOpenFlag;
    private ulong _qLadderTab;
    private QLadderRow? _qLadderEditorRow;
    private Action? _qLadderRestoreAction;
    private Action? _qLadderReleaseAction;
    private (QLadderRow Row, bool EditorFlag, Action FocusAction)? _qLadderPendingPress;
    private QLadderDragState _qLadderDragState;
    private IReadOnlyList<string> _qLadderPalette = [];

    [ObservableProperty] private QLadderCaption _qLadderCaption = new();
    [ObservableProperty] private string _qLadderCountLabel = string.Empty;
    [ObservableProperty] private bool _qLadderCollapseState;

    public event Action<bool>? QLadderCollapseAlteration;
    public event Action<string?>? QLadderNoticeAlteration;
    internal event Action<ulong, LEpisodeView>? QLadderSectionAlteration;

    internal bool QLadderGestureState => _qLadderEditorRow is not null || _qLadderPendingPress is not null
        || _qLadderDragState.QLadderDragRow is not null;

    private QLadderEntrance(
        LEpisodeEntrance lEpisode, LNumeralEntrance lNumeral, Func<string, string> lLadderPhrase,
        LRiggingEntrance lLadderRigging)
    {
        (_lLadderEpisode, _lLadderNumeral, _qLadderPhrase, _lLadderRigging) =
            (lEpisode, lNumeral, lLadderPhrase, lLadderRigging);
        QLadderHideAction = new RelayCommand(QLadderHideRun);
        QLadderShowAction = new RelayCommand(QLadderShowRun);
        QLadderSortAction = new RelayCommand(QLadderSortRun);
        QLadderDeleteAction = new RelayCommand(QLadderEntranceRemove);
        QLadderClearAction = new RelayCommand(QLadderClearRun);
        QLadderSelectAction = new RelayCommand<ulong>(lLadderId => _ = QLadderEntranceSelect(_qLadderTab, lLadderId));
        QLadderRenameAction = new RelayCommand<ulong>(QLadderEditorStart);
        QLadderShadeAction = new RelayCommand<ulong>(QLadderShadeToggle);
        QLadderCommitAction = new RelayCommand(() => QLadderEditorCommit(true));
        QLadderCancelAction = new RelayCommand(() => QLadderEditorCancel(true));
    }

    public ObservableCollection<QLadderRow> QLadderRowList { get; } = [];
    public IRelayCommand QLadderHideAction { get; }
    public IRelayCommand QLadderShowAction { get; }
    public IRelayCommand QLadderSortAction { get; }
    public IRelayCommand QLadderDeleteAction { get; }
    public IRelayCommand QLadderClearAction { get; }
    public IRelayCommand<ulong> QLadderSelectAction { get; }
    public IRelayCommand<ulong> QLadderRenameAction { get; }
    public IRelayCommand<ulong> QLadderShadeAction { get; }
    public IRelayCommand QLadderCommitAction { get; }
    public IRelayCommand QLadderCancelAction { get; }

    public static QLadderEntrance QLadderEntranceCreate(
        LEpisodeEntrance lEpisode, LNumeralEntrance lNumeral, Func<string, string> lLadderPhrase,
        LRiggingEntrance? lLadderRigging = null) =>
        new(lEpisode, lNumeral, lLadderPhrase, lLadderRigging ?? LRiggingEntrance.LRiggingEntranceCreate());

    public void QLadderEntranceOpen()
    {
        if (_qLadderOpenFlag) { return; }
        _qLadderOpenFlag = true;
        QLadderCaption = QLadderCourse.QLadderCaptionBuild(_qLadderPhrase);
        QLadderCountLabel = QLadderTitleFormat(0);
    }

    public void QLadderEntranceClose()
    {
        if (!_qLadderOpenFlag) { return; }
        _qLadderOpenFlag = false;
        _qLadderPendingPress = null;
        QLadderEditorCancel(false);
        QLadderDragCancel();
        _qLadderTab = 0UL;
        QLadderRowList.Clear();
        QLadderCountLabel = QLadderTitleFormat(0);
        QLadderNoticeAlteration?.Invoke(null);
    }

    public void QLadderPaletteApply(IReadOnlyList<string> lLadderPalette)
    {
        _qLadderPalette = lLadderPalette;
        if (_qLadderOpenFlag && _qLadderTab != 0UL)
            QLadderEntranceDraw(_qLadderTab, _lLadderEpisode.LEpisodeEntranceRead(_qLadderTab));
    }

    public void QLadderEntranceDraw(ulong lLadderTab, LEpisodeView? lLadderView)
    {
        if (!_qLadderOpenFlag) { return; }
        bool lLadderOrderFlag = lLadderView is not null
            && QLadderCourse.QLadderOrderCheck(QLadderRowList, lLadderView.LEpisodeSections);
        if (lLadderTab != _qLadderTab || !lLadderOrderFlag)
        {
            _qLadderPendingPress = null;
            QLadderEditorCancel(false);
            QLadderDragCancel();
        }
        _qLadderTab = lLadderTab;
        if (lLadderTab == 0UL || lLadderView is null)
        { QLadderRowList.Clear(); QLadderCountLabel = QLadderTitleFormat(0); return; }

        QLadderCountLabel = QLadderTitleFormat(lLadderView.LEpisodeSections.Length);
        QLadderCourse.QLadderRowSync(
            QLadderRowList, lLadderView, lLadderOrderFlag,
            lLadderOrdinal => string.Format(
                CultureInfo.CurrentCulture, _qLadderPhrase("Section.DefaultName"), lLadderOrdinal),
            QLadderTimeFormat, QLadderDurationFormat, _qLadderPalette);
    }

    public bool QLadderEntranceSelect(
        ulong lLadderTab, ulong lLadderId, bool lLadderShift = false, bool lLadderControl = false)
    {
        if (lLadderTab == 0UL) { return false; }
        QLadderSelection lLadderSelection = lLadderShift || lLadderControl
            ? QLadderCourse.QLadderSelectionBuild(
                _lLadderEpisode.LEpisodeEntranceRead(lLadderTab), lLadderId, lLadderShift, lLadderControl)
            : new([lLadderId], true, lLadderId);
        LEpisodeVerdict lLadderVerdict = _lLadderEpisode.LEpisodeSelectionSet(
            lLadderTab, lLadderSelection.QLadderSelectionList,
            lLadderSelection.QLadderAnchorPresence, lLadderSelection.QLadderAnchor);
        if (lLadderTab == _qLadderTab)
        {
            if (lLadderVerdict == LEpisodeVerdict.LEpisodeAcceptance) QLadderSectionDraw(lLadderTab, true);
            QLadderNoticeAlteration?.Invoke(lLadderVerdict == LEpisodeVerdict.LEpisodeAcceptance
                ? null : _qLadderPhrase("Flow.Section.Missing"));
        }
        return lLadderVerdict == LEpisodeVerdict.LEpisodeAcceptance;
    }

    public void QLadderCollapseSet(bool lLadderFlag)
    {
        if (lLadderFlag) { QLadderEditorCancel(false); QLadderDragCancel(); }
        QLadderCollapseState = lLadderFlag;
    }

    public bool QLadderEditorOpen()
    {
        if (!_qLadderOpenFlag || _qLadderTab == 0UL) { return false; }
        ulong[] lLadderSelection = _lLadderEpisode.LEpisodeEntranceRead(_qLadderTab).LEpisodeSelection;
        ulong lLadderId = lLadderSelection.FirstOrDefault();
        if (lLadderSelection.Length == 0
            || !QLadderRowList.Any(lLadderEntry => lLadderEntry.QLadderRowId == lLadderId)) return false;
        QLadderEditorStart(lLadderId);
        return _qLadderEditorRow is not null;
    }

    public static void QLadderDotHandle(
        object? lLadderContext, object? lLadderRowContext, int lLadderCount, Action lLadderHandleAction)
    {
        if (lLadderContext is not QLadderEntrance { _qLadderOpenFlag: true } lLadderTarget
            || lLadderRowContext is not QLadderRow lLadderRow) { return; }
        lLadderHandleAction();
        if (lLadderTarget._qLadderEditorRow is not null) { lLadderTarget.QLadderEditorCommit(false); return; }
        if (lLadderCount == 1) { lLadderTarget.QLadderShadeToggle(lLadderRow.QLadderRowId); }
    }

    public static void QLadderPressPrepare(
        object? lLadderContext, object? lLadderRowContext, bool lLadderEditorFlag, Action lLadderFocusAction)
    {
        if (lLadderContext is QLadderEntrance { _qLadderOpenFlag: true } lLadderTarget
            && lLadderRowContext is QLadderRow lLadderRow)
        { lLadderTarget._qLadderPendingPress = (lLadderRow, lLadderEditorFlag, lLadderFocusAction); }
    }

    public static void QLadderRowHandle(
        object? lLadderContext, int lLadderCount, double lLadderAbscissa, double lLadderOrdinate,
        string lLadderModifiers, Action lLadderHandleAction, Func<bool> lLadderCaptureAction,
        Action lLadderReleaseAction)
    {
        if (lLadderContext is not QLadderEntrance lLadderTarget) { return; }
        var lLadderPendingPress = lLadderTarget._qLadderPendingPress;
        lLadderTarget._qLadderPendingPress = null;
        if (!lLadderTarget._qLadderOpenFlag || lLadderPendingPress is not { } lLadderPress || lLadderPress.EditorFlag)
        { return; }
        if (lLadderTarget._qLadderEditorRow is not null)
        { lLadderHandleAction(); lLadderTarget.QLadderEditorCommit(false); return; }
        lLadderPress.FocusAction();
        if (lLadderCount == 2)
        { lLadderHandleAction(); lLadderTarget.QLadderEditorStart(lLadderPress.Row.QLadderRowId); return; }
        bool lLadderShift = lLadderModifiers.Contains("Shift", StringComparison.Ordinal);
        bool lLadderControl = lLadderModifiers.Contains("Control", StringComparison.Ordinal);
        _ = lLadderTarget.QLadderEntranceSelect(
            lLadderTarget._qLadderTab, lLadderPress.Row.QLadderRowId, lLadderShift, lLadderControl);
        if (!lLadderShift && !lLadderControl && lLadderCaptureAction())
        {
            lLadderTarget._qLadderReleaseAction = lLadderReleaseAction;
            lLadderTarget._qLadderDragState = new(lLadderAbscissa, lLadderOrdinate, lLadderPress.Row, false);
        }
    }

    public static void QLadderPanelHandle(object? lLadderContext)
    {
        if (lLadderContext is QLadderEntrance { _qLadderOpenFlag: true, _qLadderEditorRow: not null } lLadderTarget)
        { lLadderTarget.QLadderEditorCommit(false); }
    }

    public static void QLadderDragMove(
        object? lLadderContext, double lLadderAbscissa, double lLadderOrdinate,
        string lLadderButton, double lLadderHeight)
    {
        if (lLadderContext is not QLadderEntrance { _qLadderOpenFlag: true } lLadderTarget
            || lLadderTarget._qLadderDragState.QLadderDragRow is not { } lLadderRow) { return; }
        if (!string.Equals(lLadderButton, "Pressed", StringComparison.Ordinal))
        { lLadderTarget.QLadderDragCancel(); return; }
        if (!lLadderTarget._qLadderDragState.QLadderDragFlag)
        {
            LRiggingReach lLadderReach = lLadderTarget._lLadderRigging.LRiggingEntranceRead();
            if (lLadderTarget._qLadderDragState.QLadderDragAbscissa is not { } lLadderOriginAbscissa
                || lLadderTarget._qLadderDragState.QLadderDragOrdinate is not { } lLadderOriginOrdinate
                || !QLadderCourse.QLadderDragCheck(
                    lLadderAbscissa, lLadderOrdinate, lLadderOriginAbscissa, lLadderOriginOrdinate,
                    lLadderReach.LRiggingReachWidth, lLadderReach.LRiggingReachHeight))
            { return; }

            lLadderTarget._qLadderDragState = lLadderTarget._qLadderDragState with { QLadderDragFlag = true };
        }

        int lLadderSourceIndex = lLadderTarget.QLadderRowList.IndexOf(lLadderRow);
        int lLadderTargetIndex = QLadderCourse.QLadderTargetResolve(
            lLadderOrdinate, lLadderHeight, lLadderTarget.QLadderRowList.Count);
        if (lLadderSourceIndex >= 0 && lLadderTargetIndex >= 0)
        { QLadderCourse.QLadderMarkerSet(lLadderTarget.QLadderRowList, lLadderSourceIndex, lLadderTargetIndex); }
    }

    public static void QLadderDragRelease(object? lLadderContext, double lLadderOrdinate, double lLadderHeight)
    {
        if (lLadderContext is not QLadderEntrance lLadderTarget) { return; }
        if (lLadderTarget._qLadderDragState.QLadderDragRow is not { } lLadderRow)
        { lLadderTarget.QLadderDragCancel(); return; }
        bool lLadderDragFlag = lLadderTarget._qLadderDragState.QLadderDragFlag;
        lLadderTarget.QLadderDragCancel();
        if (!lLadderTarget._qLadderOpenFlag || !lLadderDragFlag || lLadderTarget._qLadderTab == 0UL) { return; }
        int lLadderTargetIndex = QLadderCourse.QLadderTargetResolve(
            lLadderOrdinate, lLadderHeight, lLadderTarget.QLadderRowList.Count);
        if (lLadderTarget.QLadderRowList.ElementAtOrDefault(lLadderTargetIndex) is { } lLadderDestination
            && lLadderDestination.QLadderRowId != lLadderRow.QLadderRowId)
        {
            ulong[] lLadderOrder = lLadderTarget.QLadderRowList
                .Select(lLadderEntry => lLadderEntry.QLadderRowId).ToArray();
            ulong lLadderTab = lLadderTarget._qLadderTab;
            LEpisodeEditReply lLadderReceipt = lLadderTarget._lLadderEpisode.LEpisodeGroupMove(
                lLadderTab, lLadderOrder, [lLadderRow.QLadderRowId], lLadderRow.QLadderRowId,
                lLadderDestination.QLadderRowId);
            lLadderTarget.QLadderReplyApply(lLadderTab, lLadderReceipt.LEpisodeEditStanding);
        }
    }

    public static void QLadderDragCancel(object? lLadderContext)
    { if (lLadderContext is QLadderEntrance lLadderTarget) { lLadderTarget.QLadderDragCancel(); } }

    public static void QLadderFocusApply(
        object? lLadderContext, object? lLadderVisibility, Action lLadderFocusAction, Action lLadderRestoreAction)
    {
        if (lLadderContext is QLadderEntrance { _qLadderOpenFlag: true } lLadderTarget && lLadderVisibility is true)
        { lLadderTarget._qLadderRestoreAction = lLadderRestoreAction; lLadderFocusAction(); }
    }

    public static void QLadderBlurHandle(object? lLadderContext, bool lLadderFocusFlag)
    {
        if (lLadderContext is QLadderEntrance { _qLadderOpenFlag: true, _qLadderEditorRow: not null } lLadderTarget
            && !lLadderFocusFlag)
        { lLadderTarget.QLadderEditorCommit(false); }
    }

    private void QLadderDragCancel()
    {
        Action? lLadderReleaseAction = _qLadderReleaseAction;
        (_qLadderReleaseAction, _qLadderDragState) = (null, default);
        QLadderCourse.QLadderMarkerClear(QLadderRowList);
        lLadderReleaseAction?.Invoke();
    }

    private void QLadderHideRun() { QLadderCollapseSet(true); QLadderCollapseAlteration?.Invoke(true); }
    private void QLadderShowRun() { QLadderCollapseSet(false); QLadderCollapseAlteration?.Invoke(false); }

    private void QLadderSortRun()
    {
        if (_qLadderOpenFlag)
        { QLadderReplyApply(_qLadderTab, _lLadderEpisode.LEpisodeEditSort(_qLadderTab).LEpisodeEditStanding); }
    }

    private void QLadderClearRun()
    {
        if (_qLadderOpenFlag)
        { QLadderReplyApply(_qLadderTab, _lLadderEpisode.LEpisodeEditClear(_qLadderTab).LEpisodeEditStanding); }
    }

    private void QLadderEntranceRemove()
    {
        if (!_qLadderOpenFlag) { return; }
        ulong[] lLadderSelection = _lLadderEpisode.LEpisodeEntranceRead(_qLadderTab).LEpisodeSelection;
        QLadderReplyApply(_qLadderTab,
            _lLadderEpisode.LEpisodeSelectionRemove(_qLadderTab, lLadderSelection).LEpisodeEditStanding);
    }

    private LEpisodeSection? QLadderSectionRead(ulong lLadderId)
    {
        foreach (LEpisodeSection lLadderSection in _lLadderEpisode.LEpisodeEntranceRead(_qLadderTab).LEpisodeSections)
            if (lLadderSection.LEpisodeIdentity == lLadderId) return lLadderSection;
        return null;
    }

    private void QLadderShadeToggle(ulong lLadderId)
    {
        if (!_qLadderOpenFlag || _qLadderTab == 0UL || QLadderSectionRead(lLadderId) is not { } lLadderSection)
            return;
        QLadderReplyApply(_qLadderTab, _lLadderEpisode.LEpisodeShadeSet(_qLadderTab, lLadderId,
            lLadderSection.LEpisodeShade == LEpisodeShade.LEpisodeShadeVisibility).LEpisodeEditStanding);
    }

    private void QLadderEditorStart(ulong lLadderId)
    {
        if (!_qLadderOpenFlag || _qLadderTab == 0UL) { return; }
        if (_qLadderEditorRow is not null) { QLadderEditorCommit(false); }
        if (QLadderRowList.FirstOrDefault(lLadderEntry => lLadderEntry.QLadderRowId == lLadderId)
            is not { } lLadderRow || QLadderSectionRead(lLadderId) is not { } lLadderSection) return;
        lLadderRow.QLadderDraftName = lLadderSection.LEpisodeName;
        lLadderRow.QLadderDraftPrefix = lLadderSection.LEpisodePrefix;
        lLadderRow.QLadderDraftSuffix = lLadderSection.LEpisodeSuffix;
        _qLadderEditorRow = lLadderRow;
        lLadderRow.QLadderRowEditing = true;
    }

    private void QLadderEditorCommit(bool lLadderFocusFlag)
    {
        if (_qLadderEditorRow is not { } lLadderRow) { return; }
        Action? lLadderRestoreAction = lLadderFocusFlag ? _qLadderRestoreAction : null;
        ulong lLadderId = lLadderRow.QLadderRowId;
        (string lLadderName, string lLadderPrefix, string lLadderSuffix) = (
            lLadderRow.QLadderDraftName, lLadderRow.QLadderDraftPrefix, lLadderRow.QLadderDraftSuffix);
        QLadderEditorCancel(false);
        QLadderReplyApply(_qLadderTab, _lLadderEpisode.LEpisodeNameSet(
            _qLadderTab, lLadderId, lLadderName, lLadderPrefix, lLadderSuffix).LEpisodeEditStanding);
        lLadderRestoreAction?.Invoke();
    }

    private void QLadderEditorCancel(bool lLadderFocusFlag)
    {
        if (_qLadderEditorRow is not { } lLadderRow) { return; }
        Action? lLadderRestoreAction = lLadderFocusFlag ? _qLadderRestoreAction : null;
        _qLadderRestoreAction = null;
        _qLadderEditorRow = null;
        lLadderRow.QLadderRowEditing = false;
        lLadderRestoreAction?.Invoke();
    }

    internal void QLadderSectionUpdate(ulong lLadderOpening)
    {
        if (_qLadderOpenFlag && lLadderOpening == _qLadderTab && _qLadderTab != 0) QLadderSectionDraw(_qLadderTab);
    }

    private LEpisodeView QLadderSectionDraw(ulong lLadderTab, bool lLadderSelectionFlag = false,
        bool lLadderChangeFlag = true)
    {
        LEpisodeView lLadderView = _lLadderEpisode.LEpisodeEntranceRead(lLadderTab);
        if (lLadderSelectionFlag) QLadderCourse.QLadderSelectionApply(QLadderRowList, lLadderView);
        else QLadderEntranceDraw(lLadderTab, lLadderView);
        if (lLadderChangeFlag) QLadderSectionAlteration?.Invoke(lLadderTab, lLadderView);
        return lLadderView;
    }

    private void QLadderReplyApply(ulong lLadderTab, LEpisodeVerdict lLadderVerdict)
    {
        if (lLadderTab != _qLadderTab || !_qLadderOpenFlag) { return; }
        LEpisodeView lLadderView = QLadderSectionDraw(lLadderTab,
            lLadderChangeFlag: lLadderVerdict == LEpisodeVerdict.LEpisodeAcceptance);
        string? lLadderNotice = lLadderView.LEpisodeVerdict != LEpisodeVerdict.LEpisodeAcceptance
            ? _qLadderPhrase("Flow.Section.Unloaded")
            : lLadderVerdict != LEpisodeVerdict.LEpisodeAcceptance
                ? _qLadderPhrase("Flow.Section.Refused") : null;
        QLadderNoticeAlteration?.Invoke(lLadderNotice);
    }

    private string QLadderTimeFormat(LHourglassReading lLadderReading) =>
        _lLadderNumeral.LNumeralEntranceFormat(
            new LNumeralSpan(lLadderReading.LHourglassSpan, LNumeralClock.LNumeralDuration));

    private string QLadderDurationFormat(LHourglassReading lLadderOrigin, LHourglassReading lLadderEnd) =>
        QLadderCourse.QLadderSpanRead(lLadderOrigin, lLadderEnd) is { } lLadderSpan
            ? _lLadderNumeral.LNumeralEntranceFormat(new LNumeralSpan(lLadderSpan, LNumeralClock.LNumeralDuration))
            : "—";

    private string QLadderTitleFormat(int lLadderCount) => lLadderCount == 0
        ? _qLadderPhrase("Section.Header.Title")
        : string.Format(CultureInfo.CurrentCulture, _qLadderPhrase("Section.Header.Count"), lLadderCount);
}
