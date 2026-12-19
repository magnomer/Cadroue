using System.Collections.ObjectModel;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QClinicEntrance : ObservableObject
{
    private static readonly string[] QClinicStageKeys =
    [
        "Container", "Truncation", "Transport", "Metadata", "Index", "Framing",
        "Config", "Timing", "Secondary", "Ffvone", "Coded", "Salvage",
    ];

    private readonly LSalveEntrance _qClinicSalve;
    private readonly Func<string, string> _qClinicWord;
    private Guid _qClinicTab;
    private string _qClinicStage = string.Empty;
    private ulong _qClinicOpening;
    private bool _qClinicOpenFlag;
    private bool _qClinicClosure;
    private int _qClinicStageIndex;

    [ObservableProperty] private QClinicCaption _qClinicCaption = new();
    [ObservableProperty] private bool _qClinicCollapseState;
    [ObservableProperty] private bool _qClinicSalvageState;
    [ObservableProperty] private bool _qClinicAbsenceState = true;
    [ObservableProperty] private bool _qClinicBodyState;
    [ObservableProperty] private bool _qClinicScanState;
    [ObservableProperty] private bool _qClinicProbeState = true;
    [ObservableProperty] private string _qClinicTitleLabel = string.Empty;
    [ObservableProperty] private string _qClinicSimpleLabel = string.Empty;
    [ObservableProperty] private string _qClinicTechnicalLabel = string.Empty;
    [ObservableProperty] private string _qClinicResultLabel = string.Empty;
    [ObservableProperty] private double _qClinicScanValue;
    [ObservableProperty] private string _qClinicProbeLabel = string.Empty;
    [ObservableProperty] private string _qClinicProbeHint = string.Empty;
    [ObservableProperty] private string _qClinicApplyLabel = string.Empty;
    [ObservableProperty] private string _qClinicApplyHint = string.Empty;
    [ObservableProperty] private string _qClinicPersistLabel = string.Empty;
    [ObservableProperty] private string _qClinicPersistHint = string.Empty;
    [ObservableProperty] private bool _qClinicProbePermit;
    [ObservableProperty] private bool _qClinicActionPermit;
    [ObservableProperty] private bool _qClinicFixedPermit;
    [ObservableProperty] private bool _qClinicApplyState;
    [ObservableProperty] private bool _qClinicPersistState;
    [ObservableProperty] private bool _qClinicRejoinState;
    [ObservableProperty] private bool _qClinicSeparateState;
    [ObservableProperty] private bool _qClinicSourceState;
    [ObservableProperty] private bool _qClinicFixedState;
    [ObservableProperty] private string _qClinicSalvageDescription = string.Empty;

    public ObservableCollection<QClinicStage> QClinicStageList { get; } = [];
    public int QClinicStageIndex
    {
        get => _qClinicStageIndex;
        set
        {
            if (SetProperty(ref _qClinicStageIndex, value) && _qClinicOpenFlag && _qClinicTab != Guid.Empty)
                QClinicEntranceShow();
        }
    }
    public IRelayCommand QClinicMinimizeAction { get; }
    public IRelayCommand QClinicMaximizeAction { get; }
    public IRelayCommand QClinicProbeAction { get; }
    public IRelayCommand QClinicApplyAction { get; }
    public IRelayCommand QClinicPersistAction { get; }
    public IRelayCommand QClinicRejoinAction { get; }
    public IRelayCommand QClinicSeparateAction { get; }
    public IRelayCommand QClinicSourceAction { get; }
    public IRelayCommand QClinicFixedAction { get; }

    public event Action<bool>? QClinicCollapseAlteration;

    private QClinicEntrance(LSalveEntrance lClinicSalve, Func<string, string> lClinicWord)
    {
        (_qClinicSalve, _qClinicWord) = (lClinicSalve, lClinicWord);
        QClinicMinimizeAction = new RelayCommand(() => QClinicCollapseSet(true));
        QClinicMaximizeAction = new RelayCommand(() => QClinicCollapseSet(false));
        QClinicProbeAction = new RelayCommand(QClinicScanRun);
        QClinicApplyAction = new RelayCommand(() => QClinicActionRun(() => QClinicSalvageState
            ? _qClinicSalve.LSalveEntranceEnable(_qClinicTab, _qClinicOpening != 0, _qClinicOpening, !QClinicApplyState)
            : _qClinicSalve.LSalveEntranceChange(
                _qClinicTab, _qClinicOpening != 0, _qClinicOpening, _qClinicStage, !QClinicApplyState)));
        QClinicPersistAction = new RelayCommand(() => QClinicActionRun(() => QClinicSalvageState
            ? _qClinicSalve.LSalveEntranceRetain(
                _qClinicTab, _qClinicOpening != 0, _qClinicOpening, !QClinicPersistState)
            : _qClinicSalve.LSalveEntrancePersist(
                _qClinicTab, _qClinicOpening != 0, _qClinicOpening, _qClinicStage, !QClinicPersistState)));
        QClinicRejoinAction = new RelayCommand(() => QClinicFormatSet(LSalveForm.LSalveFormReunion));
        QClinicSeparateAction = new RelayCommand(() => QClinicFormatSet(LSalveForm.LSalveFormSeparation));
        QClinicSourceAction = new RelayCommand(() => QClinicBasisSet(LSalveBasis.LSalveBasisSource));
        QClinicFixedAction = new RelayCommand(() => QClinicBasisSet(LSalveBasis.LSalveRepairedBasis));
    }

    public static QClinicEntrance QClinicEntranceCreate(
        LSalveEntrance lClinicSalve, Func<string, string>? lClinicWord = null) =>
        new(lClinicSalve, lClinicWord ?? (lClinicKey => lClinicKey));

    public void QClinicSelectionApply(LQuireTitle lClinicTitle, ulong lClinicOpening)
    {
        if (lClinicTitle.LQuireSelection && lClinicTitle.LQuireKind == LQuireKind.LQuireKindFix)
            QClinicEntranceSelect(lClinicTitle.LQuireIdentity, lClinicOpening);
        else
            QClinicEntranceClear();
    }

    public void QClinicEntranceOpen()
    {
        if (_qClinicClosure || _qClinicOpenFlag) { return; }
        _qClinicOpenFlag = true;
        QClinicCaption = QClinicCaptionBuild(_qClinicWord);
        QClinicStageBuild();
        QClinicStageIndex = 0;
        QClinicEmptyApply();
    }

    public void QClinicEntranceSelect(Guid lClinicTab, ulong lClinicOpening)
    {
        if (lClinicTab == Guid.Empty) { QClinicEntranceClear(); return; }
        _qClinicTab = lClinicTab;
        _qClinicOpening = lClinicOpening;
        QClinicEntranceShow();
    }

    public void QClinicEntranceClear()
    {
        _qClinicTab = Guid.Empty;
        _qClinicOpening = 0;
        _qClinicStage = string.Empty;
        if (_qClinicOpenFlag) { QClinicEmptyApply(); }
        else { QClinicScanState = false; QClinicSalvageState = false; }
    }

    public void QClinicEntranceRestore()
    {
        if (!_qClinicOpenFlag) { return; }
        QClinicCaption = QClinicCaptionBuild(_qClinicWord);
        if (_qClinicTab != Guid.Empty) { QClinicEntranceShow(); }
        else { QClinicEmptyApply(); }
    }

    public void QClinicCollapseSet(bool lClinicStrip)
    {
        QClinicCollapseState = lClinicStrip;
        QClinicCollapseAlteration?.Invoke(lClinicStrip);
    }

    public void QClinicEntranceClose()
    {
        if (_qClinicClosure) { return; }
        _qClinicClosure = true;
        QClinicEntranceClear();
        _qClinicOpenFlag = false;
        QClinicStageList.Clear();
    }

    private void QClinicEntranceShow(string? lClinicMessage = null)
    {
        if (!_qClinicOpenFlag || _qClinicTab == Guid.Empty)
        {
            if (lClinicMessage is not null) { QClinicResultLabel = lClinicMessage; }
            return;
        }
        _qClinicStage = QClinicStageRead();
        LSalveReadReply lClinicReading = _qClinicSalve.LSalveEntranceRead(
            _qClinicTab, _qClinicStage, _qClinicOpening != 0, _qClinicOpening);
        if (lClinicReading.LSalveReplyKind == LSalveReplyKind.LSalveRefusalKind)
        {
            QClinicEmptyApply("Processing.Step." + _qClinicStage,
                lClinicMessage ?? QClinicRefusalRead(lClinicReading.LSalveStanding, lClinicReading.LSalveDetail));
            return;
        }
        QClinicReadingApply(lClinicReading, lClinicMessage);
    }

    private void QClinicEmptyApply(string? lClinicTitleKey = null, string lClinicMessage = "")
    {
        bool lClinicAbsence = lClinicTitleKey is null;
        QClinicSalvageState = false;
        QClinicAbsenceState = lClinicAbsence;
        QClinicBodyState = false;
        QClinicTitleLabel = _qClinicWord(lClinicTitleKey ?? "Clinic.Header.Title");
        QClinicSimpleLabel = string.Empty;
        QClinicTechnicalLabel = string.Empty;
        QClinicLabelApply();
        QClinicActionPermit = false;
        QClinicFixedPermit = false;
        QClinicApplyState = false;
        QClinicPersistState = false;
        QClinicRejoinState = false;
        QClinicSeparateState = false;
        QClinicSourceState = false;
        QClinicFixedState = false;
        QClinicSalvageDescription = _qClinicWord("Clinic.Salvage.Basis.None");
        QClinicResultLabel = lClinicMessage;
        QClinicScanState = false;
        QClinicScanValue = 0d;
        QClinicProbeState = true;
        QClinicProbeLabel = _qClinicWord("Clinic.Diagnosis.Run");
        QClinicProbeHint = _qClinicWord("Clinic.Diagnosis.Run.Tooltip");
        QClinicProbePermit = false;
    }

    private void QClinicReadingApply(LSalveReadReply lClinicReading, string? lClinicMessage)
    {
        bool lClinicPermit = !lClinicReading.LSalveGuard;
        bool lClinicScanning = lClinicReading.LSalveScanning;
        bool lClinicSalvage = lClinicReading.LSalveReplyKind == LSalveReplyKind.LSalveSalvageKind;
        string lClinicStage = lClinicSalvage ? "Salvage" : QClinicStageRead();
        QClinicSalvageState = lClinicSalvage;
        QClinicAbsenceState = false;
        QClinicBodyState = true;
        QClinicTitleLabel = _qClinicWord("Processing.Step." + lClinicStage);
        QClinicSimpleLabel = _qClinicWord("Clinic.Step." + lClinicStage + ".Simple");
        QClinicTechnicalLabel = _qClinicWord("Clinic.Step." + lClinicStage + ".Technical");
        QClinicResultLabel = lClinicMessage ?? QClinicResultRead(lClinicReading);
        QClinicScanState = lClinicScanning;
        QClinicScanValue = lClinicReading.LSalveFraction;
        QClinicProbeLabel = _qClinicWord(lClinicScanning ? "Terms.Cancel" : "Clinic.Diagnosis.Run");
        QClinicProbeHint = _qClinicWord(lClinicScanning ? "Terms.Cancel" : "Clinic.Diagnosis.Run.Tooltip");
        QClinicActionPermit = lClinicPermit;

        if (!lClinicSalvage)
        {
            QClinicLabelApply();
            QClinicFixedPermit = false;
            QClinicApplyState = lClinicReading.LSalveStageRepair;
            QClinicPersistState = lClinicReading.LSalveStagePersistence;
            QClinicProbeState = true;
            QClinicProbePermit = lClinicPermit && (lClinicScanning || lClinicReading.LSalveStagePresence);
            return;
        }

        QClinicApplyLabel = _qClinicWord("Clinic.Salvage.Apply");
        QClinicApplyHint = _qClinicWord("Clinic.Salvage.Apply.Tooltip");
        QClinicPersistLabel = _qClinicWord("Clinic.Salvage.Persistent");
        QClinicPersistHint = _qClinicWord("Clinic.Salvage.Persistent.Tooltip");
        QClinicFixedPermit = lClinicReading.LSalveSalvageAvailability && lClinicPermit;
        QClinicApplyState = lClinicReading.LSalveSalvageActivation;
        QClinicPersistState = lClinicReading.LSalveSalvagePersistence;
        QClinicRejoinState = lClinicReading.LSalveSalvageForm is LSalveForm.LSalveFormReunion;
        QClinicSeparateState = lClinicReading.LSalveSalvageForm is LSalveForm.LSalveFormSeparation;
        QClinicSourceState = lClinicReading.LSalveSalvageBasis is LSalveBasis.LSalveBasisSource;
        QClinicFixedState = lClinicReading.LSalveSalvageBasis is LSalveBasis.LSalveRepairedBasis;
        QClinicSalvageDescription = _qClinicWord(!lClinicReading.LSalveSalvageAvailability
            ? "Clinic.Salvage.Basis.None"
            : QClinicFixedState
                ? "Clinic.Salvage.Basis.Fixed.Description"
                : "Clinic.Salvage.Basis.Source.Description");
        QClinicProbeState = lClinicScanning;
        QClinicProbePermit = lClinicPermit;
    }

    private void QClinicLabelApply()
    {
        QClinicApplyLabel = _qClinicWord("Clinic.Apply");
        QClinicApplyHint = _qClinicWord("Clinic.Apply.Tooltip");
        QClinicPersistLabel = _qClinicWord("Clinic.Persistent");
        QClinicPersistHint = _qClinicWord("Clinic.Persistent.Tooltip");
    }

    private void QClinicScanRun()
    {
        if (!_qClinicOpenFlag) { return; }
        var lClinicReply = QClinicScanState
            ? _qClinicSalve.LSalveEntranceCancel(_qClinicTab, _qClinicOpening != 0, _qClinicOpening)
            : _qClinicSalve.LSalveEntranceRun(_qClinicTab, _qClinicOpening != 0, _qClinicOpening);
        QClinicReplyShow(lClinicReply.LSalveStanding, lClinicReply.LSalveDetail);
    }

    private void QClinicActionRun(Func<LSalveEditReply> lClinicAction)
    {
        if (!_qClinicOpenFlag) { return; }
        var lClinicReply = lClinicAction();
        QClinicReplyShow(lClinicReply.LSalveEditStanding, lClinicReply.LSalveEditDetail);
    }

    private void QClinicReplyShow(LSalveVerdict lClinicStanding, string lClinicDetail)
    {
        string? lClinicMessage = lClinicStanding == LSalveVerdict.LSalveAcceptance
            ? null : QClinicRefusalRead(lClinicStanding, lClinicDetail);
        QClinicEntranceShow(lClinicMessage);
        if (lClinicMessage is not null)
        {
            OnPropertyChanged(nameof(QClinicApplyState));
            OnPropertyChanged(nameof(QClinicPersistState));
            OnPropertyChanged(nameof(QClinicRejoinState));
            OnPropertyChanged(nameof(QClinicSeparateState));
            OnPropertyChanged(nameof(QClinicSourceState));
            OnPropertyChanged(nameof(QClinicFixedState));
        }
    }

    private string QClinicResultRead(LSalveReadReply lClinicReading) =>
        QClinicDossier.QClinicResultFormat(
            lClinicReading,
            _qClinicWord,
            lClinicKind => QClinicStageList.ElementAtOrDefault((int)lClinicKind - 1)?.QClinicStageLabel);

    private string QClinicRefusalRead(LSalveVerdict lClinicStanding, string lClinicDetail)
    {
        if (!string.IsNullOrEmpty(lClinicDetail)) { return lClinicDetail; }
        return _qClinicWord(lClinicStanding switch
        {
            LSalveVerdict.LSalveReasonUnsuitability => "Clinic.Refusal.Unsuitability",
            LSalveVerdict.LSalveUnloadedReason => "Clinic.Refusal.Unloaded",
            LSalveVerdict.LSalveReasonBlockage => "Clinic.Refusal.Blockage",
            LSalveVerdict.LSalveReasonRunning => "Clinic.Result.Scanning",
            LSalveVerdict.LSalveUnknownReason or LSalveVerdict.LSalveReasonAbsence => "Clinic.Result.Unread",
            _ => "Clinic.Result.Failed",
        });
    }

    private void QClinicFormatSet(LSalveForm lClinicForm) =>
        QClinicActionRun(() => _qClinicSalve.LSalveEntranceFormat(
            _qClinicTab, _qClinicOpening != 0, _qClinicOpening, lClinicForm));

    private void QClinicBasisSet(LSalveBasis lClinicBasis) =>
        QClinicActionRun(() => _qClinicSalve.LSalveEntranceSet(
            _qClinicTab, _qClinicOpening != 0, _qClinicOpening, lClinicBasis));

    private void QClinicStageBuild()
    {
        QClinicStageList.Clear();
        foreach (string lClinicKey in QClinicStageKeys)
            QClinicStageList.Add(new QClinicStage(lClinicKey, _qClinicWord("Processing.Step." + lClinicKey)));
    }

    private string QClinicStageRead() =>
        QClinicStageList.ElementAtOrDefault(QClinicStageIndex)?.QClinicStageKey ?? string.Empty;

    private static QClinicCaption QClinicCaptionBuild(Func<string, string> lClinicWord) =>
        new(
            lClinicWord("Clinic.Header.Title"),
            lClinicWord("Clinic.Empty.Notice"),
            lClinicWord("Clinic.Result.Header"),
            lClinicWord("Clinic.Salvage.Mode.Label"),
            lClinicWord("Clinic.Salvage.Basis.Label"),
            lClinicWord("Inspector.Panel.HideTooltip"),
            lClinicWord("Inspector.Panel.ShowTooltip"),
            lClinicWord("Clinic.Salvage.Mode.Rejoin"),
            lClinicWord("Clinic.Salvage.Mode.Rejoin.Tooltip"),
            lClinicWord("Clinic.Salvage.Mode.Separate"),
            lClinicWord("Clinic.Salvage.Mode.Separate.Tooltip"),
            lClinicWord("Clinic.Salvage.Basis.Source"),
            lClinicWord("Clinic.Salvage.Basis.Source.Tooltip"),
            lClinicWord("Clinic.Salvage.Basis.Fixed"),
            lClinicWord("Clinic.Salvage.Basis.Fixed.Tooltip"));
}
