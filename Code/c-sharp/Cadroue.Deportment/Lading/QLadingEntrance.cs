using System.Collections;
using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QLadingEntrance : ObservableObject, QCoveyFilePort
{
    private readonly LRoverEntrance _qLadingPicker;
    private readonly LLadingEntrance _qLadingRoute;
    private readonly Func<string, string> _qLadingGlossary;
    private readonly LRiggingEntrance _lLadingRigging = LRiggingEntrance.LRiggingEntranceCreate();
    private IList? _qLadingSelectionList;
    private Action? _qLadingSelectAction;
    private bool _qLadingOpenFlag;
    private Guid _qLadingTab;
    private string? _qLadingPreview;
    private string[] _qLadingPathList = [];
    private bool _qLadingGuard;
    private (double Abscissa, double Ordinate)? _qLadingPendingPress;
    private QLadingDragState _qLadingDragState;

    [ObservableProperty] private QLadingCaption _qLadingCaption = new();
    [ObservableProperty] private string _qLadingNoticeLabel = string.Empty;
    [ObservableProperty] private bool _qLadingCollapseState;
    [ObservableProperty] private bool _qLadingRemoveAccess;
    [ObservableProperty] private bool _qLadingClearAccess;

    public event Action<bool>? QLadingCollapseAlteration;
    public event Action<string?>? QLadingSelectionAlteration;
    internal event Action<Guid, string[]>? QLadingPathAlteration;

    private QLadingEntrance(
        LRoverEntrance lLadingPicker, LLadingEntrance lLadingRoute,
        Func<string, string> lLadingGlossary)
    {
        (_qLadingPicker, _qLadingRoute, _qLadingGlossary) =
            (lLadingPicker, lLadingRoute, lLadingGlossary);
        QLadingFileAction = new RelayCommand(() => QLadingPickerOpen(LRoverKind.LRoverKindFiles,
            _qLadingGlossary("List.Dialog.AddFiles"), _qLadingGlossary("List.Dialog.MediaFilter")));
        QLadingFolderAction = new RelayCommand(() => QLadingPickerOpen(
            LRoverKind.LRoverKindFolders, _qLadingGlossary("List.Dialog.AddFolder"), string.Empty));
        QLadingRemoveAction = new RelayCommand(QLadingEntranceRemove);
        QLadingClearAction = new RelayCommand(QLadingEntranceClear);
        QLadingMinimizeAction = new RelayCommand(() =>
        {
            QLadingCollapseSet(true);
            QLadingCollapseAlteration?.Invoke(true);
        });
        QLadingMaximizeAction = new RelayCommand(() =>
        {
            QLadingCollapseSet(false);
            QLadingCollapseAlteration?.Invoke(false);
        });
        QLadingSelectAction = new RelayCommand(QLadingSelectionApply);
    }

    public ObservableCollection<QLadingRow> QLadingRowList { get; } = [];
    public IRelayCommand QLadingFileAction { get; }
    public IRelayCommand QLadingFolderAction { get; }
    public IRelayCommand QLadingRemoveAction { get; }
    public IRelayCommand QLadingClearAction { get; }
    public IRelayCommand QLadingMinimizeAction { get; }
    public IRelayCommand QLadingMaximizeAction { get; }
    public IRelayCommand QLadingSelectAction { get; }

    public static QLadingEntrance QLadingEntranceCreate(
        LRoverEntrance lLadingPicker, LLadingEntrance lLadingRoute,
        Func<string, string> lLadingGlossary) =>
        new(lLadingPicker, lLadingRoute, lLadingGlossary);

    public void QLadingEntranceOpen()
    {
        if (_qLadingOpenFlag) { return; }
        _qLadingOpenFlag = true;
        QLadingCaption = new(
            _qLadingGlossary("List.Header.Files"),
            _qLadingGlossary("List.Hide.Tooltip"),
            _qLadingGlossary("List.Show.Tooltip"),
            _qLadingGlossary("List.Button.AddFiles"),
            _qLadingGlossary("List.Button.AddFolder"),
            _qLadingGlossary("List.Button.RemoveFile"),
            _qLadingGlossary("List.Button.RemoveAll"));
        QLadingNoticeLabel = _qLadingGlossary("List.Empty.Notice");
        QLadingRemoveAccess = false;
        QLadingClearAccess = false;
    }

    public void QLadingEntranceClose()
    {
        _qLadingOpenFlag = false;
        _qLadingSelectionList = null;
        _qLadingSelectAction = null;
        _qLadingPreview = null;
        _qLadingPendingPress = null;
        _qLadingDragState = default;
        _qLadingTab = Guid.Empty;
        QLadingDrawRun(QLadingRowList.Clear);
        QLadingPathUpdate();
        QLadingClearAccess = false;
    }

    public static void QLadingListAttach(
        object? lLadingContext, IList? lLadingSelectionList, Action? lLadingSelectAction)
    {
        if (lLadingContext is not QLadingEntrance lLadingTarget) { return; }
        (lLadingTarget._qLadingSelectionList, lLadingTarget._qLadingSelectAction) =
            (lLadingSelectionList, lLadingSelectAction);
        if (lLadingSelectionList is null) { return; }
        lLadingTarget.QLadingDrawRun(() =>
            QLadingCourse.QLadingSelectionSync(lLadingTarget.QLadingRowList, lLadingSelectionList));
    }

    public void QLadingEntranceShow(Guid lLadingTab)
    {
        _qLadingTab = lLadingTab;
        if (!_qLadingOpenFlag) { return; }
        QLadingReadingApply(lLadingTab == Guid.Empty ? null : _qLadingRoute.LLadingBoardRead(lLadingTab));
    }

    public void QLadingCollapseSet(bool lLadingFlag) => QLadingCollapseState = lLadingFlag;

    public QLadingSelection QLadingSelectionRead()
    {
        if (!_qLadingOpenFlag) { return new(null, []); }
        return new(_qLadingPreview is not null && _qLadingPathList.Contains(_qLadingPreview)
            ? _qLadingPreview : _qLadingPathList.LastOrDefault(), _qLadingPathList);
    }

    public void QLadingEntranceUpdate()
    {
        if (_qLadingTab != Guid.Empty) { QLadingEntranceShow(_qLadingTab); }
    }

    public void QLadingEntranceUpdate(Guid lLadingTab)
    {
        if (_qLadingTab != Guid.Empty && _qLadingTab == lLadingTab) { QLadingEntranceShow(_qLadingTab); }
    }

    public static void QLadingSelectionHandle(object? lLadingContext, IList lLadingAddedList, IList lLadingRemovedList)
    {
        if (lLadingContext is not QLadingEntrance { _qLadingGuard: false, _qLadingOpenFlag: true } lLadingTarget)
        { return; }
        foreach (QLadingRow lLadingRow in lLadingRemovedList.OfType<QLadingRow>())
        { lLadingRow.QLadingRowSelection = false; }
        foreach (QLadingRow lLadingRow in lLadingAddedList.OfType<QLadingRow>())
        {
            lLadingRow.QLadingRowSelection = true;
            lLadingTarget._qLadingPreview = lLadingRow.QLadingRowPath;
        }
        lLadingTarget.QLadingSelectionRaise();
    }

    public static void QLadingPressPrepare(object? lLadingContext, double lLadingAbscissa, double lLadingOrdinate)
    {
        if (lLadingContext is QLadingEntrance { _qLadingOpenFlag: true } lLadingTarget)
        { lLadingTarget._qLadingPendingPress = (lLadingAbscissa, lLadingOrdinate); }
    }

    public static void QLadingDragStart(
        object? lLadingContext, object? lLadingRowContext, string lLadingModifiers, Action lLadingHandleAction)
    {
        if (lLadingContext is not QLadingEntrance lLadingTarget) { return; }
        var lLadingPendingPress = lLadingTarget._qLadingPendingPress;
        lLadingTarget._qLadingPendingPress = null;
        if (!lLadingTarget._qLadingOpenFlag || lLadingRowContext is not QLadingRow lLadingRow
            || lLadingPendingPress is not { } lLadingPress || lLadingRow.QLadingRowSeal)
        { lLadingTarget._qLadingDragState = default; return; }
        bool lLadingModifier = lLadingModifiers.Contains("Control", StringComparison.Ordinal)
            || lLadingModifiers.Contains("Shift", StringComparison.Ordinal);
        if (QLadingCourse.QLadingDragStart(
            lLadingTarget.QLadingRowList, lLadingRow, lLadingPress.Abscissa, lLadingPress.Ordinate,
            lLadingModifier, ref lLadingTarget._qLadingDragState))
        { lLadingHandleAction(); }
    }

    public static void QLadingDragMove(
        object? lLadingContext, double lLadingAbscissa, double lLadingOrdinate,
        string lLadingButton, Action<object> lLadingStartAction)
    {
        if (lLadingContext is not QLadingEntrance { _qLadingOpenFlag: true } lLadingTarget) { return; }
        bool lLadingPressFlag = string.Equals(lLadingButton, "Pressed", StringComparison.Ordinal);
        if (lLadingTarget._qLadingDragState.QLadingDragAbscissa is { } lLadingOriginAbscissa
            && lLadingTarget._qLadingDragState.QLadingDragOrdinate is { } lLadingOriginOrdinate
            && lLadingPressFlag)
        {
            if (!QLadingDragCheck(lLadingAbscissa, lLadingOrdinate, lLadingOriginAbscissa, lLadingOriginOrdinate,
                    lLadingTarget._lLadingRigging.LRiggingEntranceRead()))
            { return; }
        }

        if (QLadingCourse.QLadingDragMove(lLadingTarget.QLadingRowList, lLadingPressFlag,
            ref lLadingTarget._qLadingDragState) is { } lLadingPathList)
        { lLadingStartAction(new QLadingTransfer(lLadingPathList)); }
    }

    private static bool QLadingDragCheck(
        double lLadingAbscissa, double lLadingOrdinate, double lLadingOriginAbscissa, double lLadingOriginOrdinate,
        LRiggingReach lLadingReach) =>
        Math.Abs(lLadingAbscissa - lLadingOriginAbscissa) >= lLadingReach.LRiggingReachWidth
        || Math.Abs(lLadingOrdinate - lLadingOriginOrdinate) >= lLadingReach.LRiggingReachHeight;

    public static void QLadingDragRelease(object? lLadingContext)
    {
        if (lLadingContext is not QLadingEntrance { _qLadingOpenFlag: true } lLadingTarget) { return; }
        lLadingTarget._qLadingPendingPress = null;
        bool lLadingCollapse = false;
        lLadingTarget.QLadingDrawRun(() =>
        {
            lLadingCollapse = QLadingCourse.QLadingDragClear(
                lLadingTarget.QLadingRowList, ref lLadingTarget._qLadingDragState);
            if (lLadingCollapse && lLadingTarget._qLadingSelectionList is { } lLadingSelectionList)
            { QLadingCourse.QLadingSelectionSync(lLadingTarget.QLadingRowList, lLadingSelectionList); }
        });
        if (lLadingCollapse) { lLadingTarget.QLadingSelectionRaise(); }
    }

    public static void QLadingDropRun(
        object? lLadingContext, object? lLadingData, string lLadingEffects, bool lLadingHandleFlag,
        bool lLadingDropFlag, Action lLadingAcceptAction, Action lLadingRejectAction)
    {
        if (lLadingContext is QLadingEntrance lLadingTarget)
        {
            lLadingTarget.QLadingDropHandle(
                lLadingData as string[],
                lLadingEffects, lLadingHandleFlag, lLadingDropFlag, lLadingAcceptAction, lLadingRejectAction);
        }
    }

    public void QLadingDropCheck(
        string[]? lLadingPathList, string lLadingEffects, bool lLadingHandleFlag,
        Action lLadingAcceptAction, Action lLadingRejectAction) =>
        QLadingDropHandle(
            lLadingPathList,
            lLadingEffects, lLadingHandleFlag, false, lLadingAcceptAction, lLadingRejectAction);

    public void QLadingDropApply(
        string[]? lLadingPathList, string lLadingEffects, bool lLadingHandleFlag,
        Action lLadingAcceptAction, Action lLadingRejectAction) =>
        QLadingDropHandle(
            lLadingPathList,
            lLadingEffects, lLadingHandleFlag, true, lLadingAcceptAction, lLadingRejectAction);

    bool QCoveyFilePort.QCoveyFileCheck(Guid lLadingTab, IReadOnlyList<string> lLadingPathList) =>
        QLadingFileCheck(lLadingTab, lLadingPathList);

    bool QCoveyFilePort.QCoveyFileAdd(Guid lLadingTab, IReadOnlyList<string> lLadingPathList) =>
        QLadingFileAdd(lLadingTab, lLadingPathList);

    private void QLadingSelectionApply()
    {
        if (!_qLadingOpenFlag) { return; }
        if (_qLadingSelectAction is { } lLadingSelectAction)
        {
            lLadingSelectAction();
            return;
        }

        QLadingDrawRun(() =>
        {
            foreach (QLadingRow lLadingRow in QLadingRowList) { lLadingRow.QLadingRowSelection = true; }
        });
        QLadingSelectionRaise();
    }

    private void QLadingPickerOpen(LRoverKind lLadingKind, string lLadingCaption, string lLadingPattern)
    {
        if (_qLadingTab != Guid.Empty && _qLadingOpenFlag
            && _qLadingPicker.LRoverEntranceShow(
                new LRoverSheet(lLadingKind, lLadingCaption, lLadingPattern, string.Empty, string.Empty, string.Empty))
                is LRoverSelection { LRoverSelectionPaths.Count: > 0 } lLadingSelection)
        {
            _ = QLadingFileAdd(_qLadingTab, lLadingSelection.LRoverSelectionPaths);
        }
    }

    private static string[] QLadingPathRead(IReadOnlyList<string> lLadingPathList) =>
        lLadingPathList as string[] ?? lLadingPathList.ToArray();

    private bool QLadingFileCheck(Guid lLadingTab, IReadOnlyList<string> lLadingPathList) =>
        lLadingTab != Guid.Empty && lLadingTab == _qLadingTab && _qLadingOpenFlag
        && _qLadingRoute.LLadingDropCheck(lLadingTab, QLadingPathRead(lLadingPathList))
            == LLadingVerdict.LLadingAcceptance;

    private bool QLadingFileAdd(Guid lLadingTab, IReadOnlyList<string> lLadingPathList)
    {
        if (lLadingTab == Guid.Empty || lLadingTab != _qLadingTab || !_qLadingOpenFlag) { return false; }
        LLadingReading lLadingReply = _qLadingRoute.LLadingEntranceAdd(lLadingTab, QLadingPathRead(lLadingPathList));
        QLadingMutationApply(lLadingReply);
        return lLadingReply.LLadingReadingAddition;
    }

    private void QLadingDropHandle(
        string[]? lLadingPathList, string lLadingEffects, bool lLadingHandleFlag, bool lLadingDropFlag,
        Action lLadingAcceptAction, Action lLadingRejectAction)
    {
        if (lLadingHandleFlag || lLadingPathList is not { Length: > 0 }) { return; }
        bool lLadingAcceptance = (lLadingEffects.Contains("Copy", StringComparison.Ordinal)
            || lLadingEffects.Contains("All", StringComparison.Ordinal))
            && (lLadingDropFlag
                ? QLadingFileAdd(_qLadingTab, lLadingPathList)
                : QLadingFileCheck(_qLadingTab, lLadingPathList));
        if (lLadingAcceptance) { lLadingAcceptAction(); } else { lLadingRejectAction(); }
    }

    private void QLadingEntranceRemove()
    {
        if (!_qLadingOpenFlag || _qLadingTab == Guid.Empty) { return; }
        ulong[] lLadingRemoval = QLadingCourse.QLadingRemovalRead(QLadingRowList);
        if (lLadingRemoval.Length > 0)
        {
            QLadingMutationApply(_qLadingRoute.LLadingEntranceRemove(_qLadingTab, lLadingRemoval));
        }
    }

    private void QLadingEntranceClear()
    {
        if (_qLadingOpenFlag && _qLadingTab != Guid.Empty)
        {
            QLadingMutationApply(_qLadingRoute.LLadingEntranceClear(_qLadingTab));
        }
    }

    private void QLadingMutationApply(LLadingReading lLadingReply)
    {
        if (lLadingReply.LLadingVerdict == LLadingVerdict.LLadingAcceptance || QLadingRowList.Count == 0)
        {
            QLadingReadingApply(lLadingReply);
        }
    }

    private void QLadingReadingApply(LLadingReading? lLadingReply)
    {
        if (!_qLadingOpenFlag) { return; }
        _qLadingPendingPress = null;
        _qLadingDragState = default;
        LLadingSelection? lLadingSelection = _qLadingTab == Guid.Empty
            || lLadingReply is { LLadingNumberPresence: true }
            ? null : _qLadingRoute.LLadingSelectionRead(_qLadingTab);
        QLadingNoticeLabel = _qLadingGlossary(lLadingReply?.LLadingVerdict switch
        {
            LLadingVerdict.LLadingReasonAbsence => "Tab.Refusal.Absence",
            LLadingVerdict.LLadingReasonUnavailability => "Action.Cause.Unavailability",
            _ => "List.Empty.Notice",
        });
        _qLadingPreview = lLadingSelection is { LLadingPreviewPresence: true }
            ? lLadingSelection.LLadingSelectionPreview : null;
        QLadingDrawRun(() =>
        {
            QLadingCourse.QLadingCourseBuild(
                QLadingRowList, lLadingReply, lLadingSelection, _qLadingGlossary("List.Locked.Tooltip"));
            if (_qLadingSelectionList is { } lLadingSelectionList)
            {
                QLadingCourse.QLadingSelectionSync(QLadingRowList, lLadingSelectionList);
            }
        });
        QLadingClearAccess = QLadingRowList.Any(lLadingRow => !lLadingRow.QLadingRowSeal);
        if (lLadingReply is { LLadingNumberPresence: true })
        {
            QLadingSelectionRaise();
            _ = _qLadingRoute.LLadingPendingClear(_qLadingTab);
        }
        else { QLadingPathUpdate(); }
    }

    private void QLadingPathUpdate()
    {
        _qLadingPathList = QLadingCourse.QLadingPathRead(QLadingRowList);
        QLadingPathAlteration?.Invoke(_qLadingTab, _qLadingPathList);
        QLadingRemoveAccess = QLadingRowList.Any(
            lLadingRow => lLadingRow.QLadingRowSelection && !lLadingRow.QLadingRowSeal);
    }

    private void QLadingSelectionRaise()
    {
        QLadingPathUpdate();
        string? lLadingPreview = QLadingSelectionRead().QLadingSelectionCurrent;
        _qLadingPreview = lLadingPreview;
        if (_qLadingTab != Guid.Empty)
        {
            _ = _qLadingRoute.LLadingSelectionSave(_qLadingTab,
                QLadingCourse.QLadingNumberRead(QLadingRowList),
                lLadingPreview is not null, lLadingPreview ?? string.Empty);
        }

        QLadingSelectionAlteration?.Invoke(lLadingPreview);
    }

    private void QLadingDrawRun(Action lLadingAction)
    {
        _qLadingGuard = true;
        try { lLadingAction(); }
        finally { _qLadingGuard = false; }
    }
}
