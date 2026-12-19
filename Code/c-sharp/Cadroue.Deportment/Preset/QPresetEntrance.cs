using System.Collections.ObjectModel;
using Cadroue.Capsule;
using Cadroue.Deportment.Kiln;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
namespace Cadroue.Deportment;

public sealed partial class QPresetEntrance : ObservableObject
{
    private const string QPresetJsonExtension = "json";
    private readonly LRoverEntrance _qPresetPicker;
    private readonly LFormularyEntrance _qPresetCatalogue;
    private readonly LRiggingEntrance _qPresetRigging;
    private readonly QKilnEntrance _qPresetEditor;
    private readonly LFootageEntrance _qPresetFootage;
    private readonly Func<string, string> _qPresetWord;
    private readonly QPresetDrag _qPresetDrag = new();
    private readonly List<ulong> _qPresetOrder = [];
    private readonly Dictionary<string, bool> _qPresetCollapse = new(StringComparer.Ordinal);
    private Guid _qPresetTab;
    private LQuireKind? _qPresetKind;
    private ulong? _qPresetSelection, _qPresetEditId, _qPresetTrackOpening, _qPresetFocusId;
    private Action? _qPresetRestoreAction;
    private (QPresetRow, bool, Action)? _qPresetPendingPress;
    private string _qPresetExportName = string.Empty;
    private bool _qPresetOpenFlag;
    [ObservableProperty] private string _qPresetTitle = string.Empty, _qPresetNotice = string.Empty;
    [ObservableProperty] private bool _qPresetCollapseState, _qPresetAccess = true;
    [ObservableProperty] private string _qPresetToggleCaption = string.Empty, _qPresetCreateCaption = string.Empty;
    [ObservableProperty] private string _qPresetDeleteCaption = string.Empty, _qPresetConfigureCaption = string.Empty;
    [ObservableProperty] private string _qPresetExportCaption = string.Empty, _qPresetImportCaption = string.Empty;
    [ObservableProperty] private string _qPresetAcceptCaption = string.Empty, _qPresetRevertCaption = string.Empty;
    [ObservableProperty] private bool _qPresetCreateAccess, _qPresetConfigureAccess, _qPresetDeleteAccess;
    [ObservableProperty] private bool _qPresetExportAccess, _qPresetImportAccess;
    [ObservableProperty] private string _qPresetSummaryCaption = string.Empty, _qPresetWrapperCaption = string.Empty;
    [ObservableProperty] private string _qPresetPictureCaption = string.Empty, _qPresetSoundCaption = string.Empty;
    [ObservableProperty] private string _qPresetDestinationCaption = string.Empty, _qPresetWrapper = string.Empty;
    [ObservableProperty] private string _qPresetPicture = string.Empty, _qPresetSound = string.Empty;
    [ObservableProperty] private string _qPresetDestination = string.Empty, _qPresetTrackCaption = string.Empty;
    [ObservableProperty] private string _qPresetTrackState = string.Empty, _qPresetTrackNotice = string.Empty;
    [ObservableProperty] private bool _qPresetTrackPresence, _qPresetResetAccess;
    [ObservableProperty] private string _qPresetResetCaption = string.Empty, _qPresetResetTip = string.Empty;
    [ObservableProperty] private string _qPresetTrackHint = string.Empty;

    public event Action<bool>? QPresetCollapseAlteration;
    private QPresetEntrance(
        LRoverEntrance qPresetPicker, LFormularyEntrance qPresetCatalogue, QKilnEntrance qPresetEditor,
        LRiggingEntrance qPresetRigging, Func<string, string> qPresetWord, LFootageEntrance qPresetFootage)
    {
        (_qPresetPicker, _qPresetCatalogue, _qPresetEditor, _qPresetRigging, _qPresetWord, _qPresetFootage) =
            (qPresetPicker, qPresetCatalogue, qPresetEditor, qPresetRigging, qPresetWord, qPresetFootage);
        (QPresetToggleAction, QPresetCreateAction, QPresetDeleteAction, QPresetConfigureAction) = (
            new RelayCommand(QPresetToggleRun),
            new RelayCommand(() =>
                QPresetActionApply(_qPresetCatalogue.LFormularyPresetCreate(_qPresetTab), null, true)),
            new RelayCommand(QPresetDeleteRun), new RelayCommand(QPresetConfigureRun));
        (QPresetExportAction, QPresetImportAction, QPresetCommitAction, QPresetCancelAction) = (
            new RelayCommand(() => QPresetTransferRun(true)), new RelayCommand(() => QPresetTransferRun(false)),
            new RelayCommand(() => QPresetCommitRun(true)), new RelayCommand(QPresetCancelRun));
        (QPresetGroupAction, QPresetSelectAction, QPresetAcceptAction, QPresetRevertAction) = (
            new RelayCommand<string>(QPresetGroupToggle), new RelayCommand<ulong>(QPresetSelectRun),
            new RelayCommand<ulong>(qPresetId =>
                QPresetActionApply(_qPresetCatalogue.LFormularyCardApply(_qPresetTab, qPresetId, 1), qPresetId)),
            new RelayCommand<ulong>(qPresetId =>
                QPresetActionApply(_qPresetCatalogue.LFormularyCardApply(_qPresetTab, qPresetId, 0), qPresetId)));
        (QPresetRenameAction, QPresetUpAction, QPresetDownAction) = (
            new RelayCommand<ulong>(QPresetRenameStart),
            new RelayCommand<ulong>(qPresetId => QPresetOrderMove(qPresetId, -1)),
            new RelayCommand<ulong>(qPresetId => QPresetOrderMove(qPresetId, 1)));
        (QPresetResetAction, QPresetTrackAction) = (
            new RelayCommand(QPresetTrackReset), new RelayCommand<QPresetTrack>(QPresetTrackToggle));
    }
    public ObservableCollection<QPresetEntry> QPresetEntryList { get; } = [];
    public ObservableCollection<QPresetTrack> QPresetTrackList { get; } = [];
    public IRelayCommand QPresetToggleAction { get; }
    public IRelayCommand QPresetCreateAction { get; }
    public IRelayCommand QPresetDeleteAction { get; }
    public IRelayCommand QPresetConfigureAction { get; }
    public IRelayCommand QPresetExportAction { get; }
    public IRelayCommand QPresetImportAction { get; }
    public IRelayCommand<string> QPresetGroupAction { get; }
    public IRelayCommand<ulong> QPresetSelectAction { get; }
    public IRelayCommand<ulong> QPresetAcceptAction { get; }
    public IRelayCommand<ulong> QPresetRevertAction { get; }
    public IRelayCommand<ulong> QPresetRenameAction { get; }
    public IRelayCommand QPresetCommitAction { get; }
    public IRelayCommand QPresetCancelAction { get; }
    public IRelayCommand<ulong> QPresetUpAction { get; }
    public IRelayCommand<ulong> QPresetDownAction { get; }
    public IRelayCommand QPresetResetAction { get; }
    public IRelayCommand<QPresetTrack> QPresetTrackAction { get; }

    public static QPresetEntrance QPresetEntranceCreate(
        LRoverEntrance qPresetPicker, LFormularyEntrance qPresetCatalogue, QKilnEntrance qPresetEditor,
        LFootageEntrance qPresetFootage, LRiggingEntrance qPresetRigging, Func<string, string>? qPresetWord = null) =>
        new(qPresetPicker, qPresetCatalogue, qPresetEditor, qPresetRigging,
            qPresetWord ?? (qPresetKey => qPresetKey), qPresetFootage);

    public void QPresetEntranceOpen()
    {
        if (_qPresetOpenFlag) return;
        _qPresetOpenFlag = true;
        QPresetPanel.QPresetCaptionApply(this, _qPresetWord);
        QPresetToggleSync(); QPresetEntranceUpdate();
    }
    internal LFootageTrackReading? QPresetEntranceAttach(Guid qPresetTab, LQuireKind? qPresetKind, ulong qPresetOpening)
    {
        bool qPresetEditFlag = _qPresetTab == qPresetTab && _qPresetEditId is not null;
        (_qPresetTab, _qPresetKind) = (qPresetTab, qPresetKind);
        return QPresetEntranceUpdate(qPresetOpening, qPresetEditFlag);
    }
    public void QPresetSealSet(bool qPresetSeal)
    {
        QPresetAccess = !qPresetSeal;
        if (qPresetSeal) QPresetActionStop();
    }
    public void QPresetEntranceClose()
    {
        if (!_qPresetOpenFlag) return;
        _qPresetOpenFlag = false;
        QPresetRowsReset(); QPresetTrackClear();
        (_qPresetTab, _qPresetKind) = (Guid.Empty, null);
    }
    public static void QPresetPressPrepare(
        object? qPresetContext, object? qPresetRowContext, bool qPresetEditorFlag, Action qPresetFocusAction)
    {
        if (qPresetContext is QPresetEntrance { _qPresetOpenFlag: true } qPresetTarget
            && qPresetRowContext is QPresetRow qPresetRow)
            qPresetTarget._qPresetPendingPress = (qPresetRow, qPresetEditorFlag, qPresetFocusAction);
    }
    public static void QPresetRowHandle(
        object? qPresetContext, int qPresetCount, double qPresetAbscissa, double qPresetOrdinate,
        Action qPresetHandleAction, Func<bool> qPresetCaptureAction, Action qPresetReleaseAction)
    {
        if (qPresetContext is not QPresetEntrance qPresetTarget) return;
        var qPresetPendingPress = qPresetTarget._qPresetPendingPress;
        qPresetTarget._qPresetPendingPress = null;
        if (!qPresetTarget._qPresetOpenFlag
            || qPresetPendingPress is not (QPresetRow qPresetRow, bool qPresetEditorFlag, Action qPresetFocusAction)
            || qPresetEditorFlag) return;
        if (qPresetTarget._qPresetEditId is not null)
        { qPresetHandleAction(); qPresetTarget.QPresetCommitRun(false); return; }
        qPresetFocusAction();
        if (qPresetCount >= 2)
        {
            if (qPresetRow.QPresetRowNaming)
            { qPresetTarget.QPresetRenameStart(qPresetRow.QPresetRowId); qPresetHandleAction(); }
            return;
        }
        if (qPresetCount == 1)
            qPresetTarget._qPresetDrag.QPresetDragStart(
                qPresetRow, qPresetAbscissa, qPresetOrdinate, qPresetCaptureAction, qPresetReleaseAction);
    }
    public static void QPresetPanelHandle(object? qPresetContext)
    {
        if (qPresetContext is QPresetEntrance { _qPresetOpenFlag: true, _qPresetEditId: not null } qPresetTarget)
            qPresetTarget.QPresetCommitRun(false);
    }
    public static void QPresetDragMove(
        object? qPresetContext, double qPresetAbscissa, double qPresetOrdinate, string qPresetButton,
        double qPresetHeight)
    {
        if (qPresetContext is not QPresetEntrance { _qPresetOpenFlag: true } qPresetTarget
            || qPresetTarget._qPresetDrag.QPresetDragRow is null) return;
        bool qPresetPastFlag = !qPresetTarget._qPresetDrag.QPresetDragState
            && qPresetTarget._qPresetDrag.QPresetDragCheck(
                qPresetAbscissa, qPresetOrdinate, qPresetTarget._qPresetRigging.LRiggingEntranceRead());
        qPresetTarget._qPresetDrag.QPresetDragMove(
            qPresetOrdinate, qPresetHeight, string.Equals(qPresetButton, "Pressed", StringComparison.Ordinal),
            qPresetPastFlag, qPresetTarget.QPresetEntryList);
    }
    public static void QPresetDragRelease(object? qPresetContext, double qPresetOrdinate, double qPresetHeight)
    {
        if (qPresetContext is not QPresetEntrance qPresetTarget) return;
        (QPresetRow? qPresetRow, int qPresetSourceIndex, int qPresetSlot, bool qPresetActiveFlag) =
            qPresetTarget._qPresetDrag.QPresetDragRelease(
                qPresetOrdinate, qPresetHeight, qPresetTarget.QPresetEntryList);
        if (!qPresetTarget._qPresetOpenFlag || qPresetRow is null) return;
        if (!qPresetActiveFlag) qPresetTarget.QPresetSelectRun(qPresetRow.QPresetRowId);
        else if (qPresetSourceIndex >= 0 && qPresetSlot >= 0)
            qPresetTarget.QPresetDropApply(qPresetSourceIndex, qPresetSlot);
    }
    public static void QPresetDragCancel(object? qPresetContext)
    {
        if (qPresetContext is QPresetEntrance qPresetTarget)
            qPresetTarget._qPresetDrag.QPresetDragCancel(qPresetTarget.QPresetEntryList);
    }
    public static void QPresetFocusApply(
        object? qPresetContext, object? qPresetVisibility, Action qPresetFocusAction, Action qPresetRestoreAction)
    {
        if (qPresetContext is not QPresetEntrance { _qPresetOpenFlag: true } qPresetTarget
            || qPresetVisibility is not true) return;
        qPresetTarget._qPresetRestoreAction = qPresetRestoreAction;
        if (SynchronizationContext.Current is { } qPresetThread) qPresetThread.Post(_ => qPresetFocusAction(), null);
        else qPresetFocusAction();
    }
    public static void QPresetBlurHandle(object? qPresetContext)
    {
        if (qPresetContext is QPresetEntrance { _qPresetOpenFlag: true, _qPresetEditId: not null } qPresetTarget)
            qPresetTarget.QPresetCommitRun(false);
    }
    public static void QPresetFocusCheck(object? qPresetContext, object? qPresetRowContext, Action qPresetFocusAction)
    {
        if (qPresetContext is QPresetEntrance { _qPresetOpenFlag: true } qPresetTarget
            && qPresetRowContext is QPresetRow qPresetRow && qPresetTarget._qPresetFocusId == qPresetRow.QPresetRowId)
        { qPresetTarget._qPresetFocusId = null; qPresetFocusAction(); }
    }
    private void QPresetToggleRun()
    {
        if (!_qPresetOpenFlag) return;
        QPresetCollapseSet(!QPresetCollapseState);
        QPresetCollapseAlteration?.Invoke(QPresetCollapseState);
    }
    internal void QPresetCollapseSet(bool qPresetFlag) { QPresetCollapseState = qPresetFlag; QPresetToggleSync(); }
    private void QPresetToggleSync() =>
        QPresetToggleCaption = _qPresetWord(
            QPresetCollapseState ? "ExportPreset.Group.Expand" : "ExportPreset.Group.Collapse")
            + " " + _qPresetWord("Terms.Export");
    private void QPresetDeleteRun()
    {
        if (QPresetDeleteAccess && _qPresetSelection is ulong qPresetId)
            QPresetActionApply(_qPresetCatalogue.LFormularyPresetDelete(_qPresetTab, qPresetId));
    }
    private void QPresetConfigureRun()
    {
        if (_qPresetTab == Guid.Empty || _qPresetSelection is null) return;
        _ = _qPresetEditor.QKilnEntranceOpen(_qPresetTab); QPresetEntranceUpdate();
    }
    private LFootageTrackReading? QPresetEntranceUpdate(ulong? qPresetOpening = null, bool qPresetEditFlag = false)
    {
        if (!_qPresetOpenFlag) return null;
        LFootageTrackReading? qPresetReading = null;
        if (_qPresetTab != Guid.Empty && _qPresetKind == LQuireKind.LQuireKindDivision
            && (qPresetOpening ?? _qPresetFootage.LFootageEntranceRead().LFootageOpening) != 0)
        {
            qPresetReading = _qPresetFootage.LFootageTrackRead(_qPresetTab);
            _qPresetTrackOpening = QPresetTrackPart.QPresetTrackApply(
                this, qPresetReading, LFootageVerdict.LFootageAcceptance, _qPresetWord);
        }
        else QPresetTrackClear();
        if (!qPresetEditFlag) QPresetCatalogueUpdate();
        return qPresetReading;
    }
    private void QPresetCatalogueUpdate()
    {
        if (_qPresetTab == Guid.Empty)
        {
            QPresetRowsReset();
            QPresetPanel.QPresetSummaryApply(this, null, false, _qPresetWord);
            return;
        }
        LFormularyView qPresetCatalogue = _qPresetCatalogue.LFormularyTabRead(_qPresetTab);
        QPresetRowsReset();
        if (qPresetCatalogue.LFormularyVerdict != LFormularyVerdict.LFormularyAcceptance)
        {
            QPresetPanel.QPresetSummaryApply(this, null, false, _qPresetWord, QPresetPanel.QPresetRefusalRead(
                _qPresetWord, qPresetCatalogue.LFormularyVerdict, qPresetCatalogue.LFormularyDetail));
            return;
        }
        (_qPresetSelection, _qPresetExportName) =
            (qPresetCatalogue.LFormularyIdentifier, qPresetCatalogue.LFormularySelection);
        QPresetDeleteAccess = QPresetPanel.QPresetCatalogueLoad(
            qPresetCatalogue, _qPresetKind, _qPresetCollapse, QPresetEntryList, _qPresetOrder, _qPresetWord);
        QPresetPanel.QPresetSummaryApply(this, qPresetCatalogue, _qPresetTab != Guid.Empty, _qPresetWord);
    }
    private void QPresetGroupToggle(string? qPresetKey)
    {
        if (!_qPresetOpenFlag || string.IsNullOrEmpty(qPresetKey)) return;
        QPresetActionStop();
        QPresetPanel.QPresetCollapseToggle(QPresetEntryList, _qPresetCollapse, qPresetKey);
        QPresetCatalogueUpdate();
    }
    private void QPresetSelectRun(ulong qPresetId)
    {
        if (_qPresetOpenFlag && _qPresetEditId is null)
            QPresetActionApply(_qPresetCatalogue.LFormularyTabSelect(_qPresetTab, qPresetId), qPresetId);
    }
    private void QPresetTransferRun(bool qPresetDirection)
    {
        if (!_qPresetOpenFlag || _qPresetTab == Guid.Empty) return;
        ulong qPresetId = 0;
        if (qPresetDirection) { if (_qPresetSelection is not ulong qPresetChoice) return; qPresetId = qPresetChoice; }
        string qPresetName = qPresetDirection
            ? (_qPresetExportName.Length > 0 ? _qPresetExportName : qPresetId.ToString()) : string.Empty;
        LRoverAnswer qPresetAnswer = _qPresetPicker.LRoverEntranceShow(
            QPresetPanel.QPresetSheetBuild(qPresetDirection, _qPresetWord, qPresetName, QPresetJsonExtension));
        if (qPresetAnswer is LRoverOwnerAbsence or LRoverRefusal)
            QPresetNotice = _qPresetWord("ExportPreset.Error.Picker");
        else if (qPresetAnswer is LRoverSelection qPresetSelection
            && qPresetSelection.LRoverSelectionPaths.FirstOrDefault() is { } qPresetPath)
            QPresetActionApply(qPresetDirection
                ? _qPresetCatalogue.LFormularyPresetExport(_qPresetTab, qPresetId, qPresetPath)
                : _qPresetCatalogue.LFormularyPresetImport(_qPresetTab, qPresetPath));
    }
    private void QPresetRenameStart(ulong qPresetId)
    {
        if (!_qPresetOpenFlag || _qPresetEditId is not null) return;
        int qPresetIndex = QPresetPanel.QPresetRowFind(QPresetEntryList, qPresetId);
        if (QPresetEntryList.ElementAtOrDefault(qPresetIndex) is not QPresetRow { QPresetRowNaming: true } qPresetRow)
            return;
        QPresetActionStop();
        (qPresetRow.QPresetRowDraft, qPresetRow.QPresetRowEditing, _qPresetEditId) =
            (qPresetRow.QPresetRowName, true, qPresetId);
    }
    private void QPresetCommitRun(bool qPresetFocus)
    {
        if (_qPresetEditId is not ulong qPresetId) return;
        int qPresetIndex = QPresetPanel.QPresetRowFind(QPresetEntryList, qPresetId);
        string qPresetName = QPresetEntryList.ElementAtOrDefault(qPresetIndex) is QPresetRow qPresetRow
            ? qPresetRow.QPresetRowDraft : string.Empty;
        Action? qPresetRestoreAction = _qPresetRestoreAction;
        QPresetEditorStop();
        QPresetActionApply(_qPresetCatalogue.LFormularyPresetUpdate(_qPresetTab, qPresetId, qPresetName),
            qPresetFocus ? qPresetId : null, qPresetRenameFlag: true);
        if (qPresetFocus && _qPresetFocusId is null) qPresetRestoreAction?.Invoke();
    }
    private void QPresetCancelRun()
    {
        if (_qPresetEditId is null) return;
        Action? qPresetRestoreAction = _qPresetRestoreAction;
        QPresetEditorStop();
        qPresetRestoreAction?.Invoke();
    }
    private void QPresetEditorStop()
    {
        _qPresetRestoreAction = null;
        if (_qPresetEditId is not ulong qPresetId) return;
        _qPresetEditId = null;
        int qPresetIndex = QPresetPanel.QPresetRowFind(QPresetEntryList, qPresetId);
        if (QPresetEntryList.ElementAtOrDefault(qPresetIndex) is QPresetRow qPresetRow)
            (qPresetRow.QPresetRowEditing, qPresetRow.QPresetRowDraft) = (false, string.Empty);
    }
    private void QPresetDropApply(int qPresetSourceIndex, int qPresetSlot)
    {
        if (QPresetEntryList.ElementAtOrDefault(qPresetSourceIndex)
            is not QPresetRow { QPresetRowPlacement: true } qPresetSource) return;
        if (QPresetEntryList.OfType<QPresetRow>().Count(qPresetRow => qPresetRow.QPresetRowUser) != _qPresetOrder.Count)
            return;
        int qPresetTarget = QPresetPanel.QPresetTargetResolve(QPresetEntryList, qPresetSourceIndex, qPresetSlot);
        QPresetActionApply(_qPresetCatalogue.LFormularyPresetMove(
            _qPresetTab, qPresetSource.QPresetRowId, nuint.CreateChecked(qPresetTarget), _qPresetOrder.ToArray()),
            qPresetSource.QPresetRowId);
    }
    private void QPresetOrderMove(ulong qPresetId, int qPresetDirection)
    {
        if (!_qPresetOpenFlag || _qPresetEditId is not null) return;
        int qPresetIndex = QPresetPanel.QPresetRowFind(QPresetEntryList, qPresetId);
        if (QPresetEntryList.ElementAtOrDefault(qPresetIndex) is not QPresetRow { QPresetRowPlacement: true }) return;
        QPresetActionApply(_qPresetCatalogue.LFormularyRelativeMove(
            _qPresetTab, qPresetId, qPresetDirection,
            QPresetPanel.QPresetEligibilityRead(QPresetEntryList, _qPresetOrder.Count), _qPresetOrder.ToArray()),
            qPresetId);
    }
    private void QPresetActionStop() { _qPresetDrag.QPresetDragCancel(QPresetEntryList); QPresetEditorStop(); }
    private void QPresetRowsReset()
    {
        QPresetActionStop(); QPresetEntryList.Clear(); _qPresetOrder.Clear();
        (_qPresetSelection, _qPresetExportName, _qPresetFocusId, _qPresetPendingPress, QPresetDeleteAccess) =
            (null, string.Empty, null, null, false);
    }
    private void QPresetActionApply(
        LFormularyReply qPresetReply, ulong? qPresetFocusId = null, bool qPresetCreation = false,
        bool qPresetRenameFlag = false)
    {
        if (!_qPresetOpenFlag) return;
        if (qPresetReply.LFormularyVerdict == LFormularyVerdict.LFormularyAcceptance)
        {
            if (qPresetCreation) _ = _qPresetCollapse.Remove($"{LFormularyOrigin.LFormularyOriginUser}:");
            QPresetEntranceUpdate();
            QPresetFocusSet(qPresetCreation ? _qPresetSelection : qPresetFocusId);
        }
        else if (qPresetReply.LFormularyVerdict != LFormularyVerdict.LFormularyReasonStasis)
            QPresetNotice = QPresetPanel.QPresetRefusalRead(
                _qPresetWord, qPresetReply.LFormularyVerdict, qPresetReply.LFormularyDetail);
        else if (qPresetRenameFlag) QPresetNotice = string.Empty;
    }
    private void QPresetFocusSet(ulong? qPresetFocusId) =>
        _qPresetFocusId = qPresetFocusId is ulong qPresetId
            && QPresetPanel.QPresetRowFind(QPresetEntryList, qPresetId) >= 0 ? qPresetId : null;
    private void QPresetTrackApply(LFootageTrackReading qPresetReading) =>
        _qPresetTrackOpening = QPresetTrackPart.QPresetTrackApply(this,
            qPresetReading.LFootageVerdict == LFootageVerdict.LFootageAcceptance
                ? qPresetReading : _qPresetFootage.LFootageTrackRead(_qPresetTab),
            qPresetReading.LFootageVerdict, _qPresetWord);
    private void QPresetTrackToggle(QPresetTrack? qPresetTrack)
    {
        if (!_qPresetOpenFlag || qPresetTrack is null || _qPresetTrackOpening is not ulong qPresetOpening
            || _qPresetTab == Guid.Empty || _qPresetKind != LQuireKind.LQuireKindDivision) return;
        QPresetTrackApply(_qPresetFootage.LFootageTrackSet(
            _qPresetTab, qPresetOpening, qPresetTrack.QPresetTrackIndex, !qPresetTrack.QPresetTrackSelection));
    }
    private void QPresetTrackReset()
    {
        if (_qPresetOpenFlag && _qPresetTrackOpening is ulong qPresetOpening)
            QPresetTrackApply(_qPresetFootage.LFootageTrackReset(_qPresetTab, qPresetOpening));
    }
    private void QPresetTrackClear()
    { QPresetTrackPart.QPresetTrackClear(this); _qPresetTrackOpening = null; QPresetTrackPresence = false; }
}
