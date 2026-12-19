using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Globalization;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

public sealed partial class QWatchmanEntrance : ObservableObject
{
    private readonly LWatchmanEntrance _lWatchmanDetector;
    private readonly QRosetteEntrance _qWatchmanRosette;
    private readonly Func<string, string>? _qWatchmanPhrase;
    private Guid _qWatchmanTab;
    private string _qWatchmanStage = string.Empty;
    private LWatchmanView? _qWatchmanSheet;
    private bool _qWatchmanOpenFlag, _qWatchmanWriting;
    private int _qWatchmanOptionIndex = -1;

    [ObservableProperty] private bool _qWatchmanCollapseState = true;
    [ObservableProperty] private bool _qWatchmanStagePresence;
    [ObservableProperty] private bool _qWatchmanColorPresence;
    [ObservableProperty] private bool _qWatchmanRunning;
    [ObservableProperty] private bool _qWatchmanBodyAccess;
    [ObservableProperty] private bool _qWatchmanRunAccess;
    [ObservableProperty] private bool _qWatchmanActivation;
    [ObservableProperty] private bool _qWatchmanPersistence;
    [ObservableProperty] private double _qWatchmanProgress;
    [ObservableProperty] private string _qWatchmanTitle = string.Empty;
    [ObservableProperty] private string _qWatchmanNotice = string.Empty;
    [ObservableProperty] private string _qWatchmanHideCaption = string.Empty;
    [ObservableProperty] private string _qWatchmanShowCaption = string.Empty;
    [ObservableProperty] private string _qWatchmanEnableCaption = string.Empty;
    [ObservableProperty] private string _qWatchmanPersistenceCaption = string.Empty;
    [ObservableProperty] private string _qWatchmanRunCaption = string.Empty;
    [ObservableProperty] private string _qWatchmanOptionCaption = string.Empty;

    public event Action<bool>? QWatchmanCollapseAlteration;
    internal event Action<Guid, string, LWatchmanView>? QWatchmanAlteration;
    internal event Action<Guid, string>? QWatchmanFailureAlteration;

    private QWatchmanEntrance(
        LWatchmanEntrance lWatchmanDetector,
        QRosetteEntrance qWatchmanRosette, Func<string, string>? lWatchmanPhrase)
    {
        (_lWatchmanDetector, _qWatchmanRosette, _qWatchmanPhrase) =
            (lWatchmanDetector, qWatchmanRosette, lWatchmanPhrase);
        QWatchmanHideAction = new RelayCommand(() => QWatchmanCollapseSet(true));
        QWatchmanShowAction = new RelayCommand(() => QWatchmanCollapseSet(false));
        QWatchmanEnableAction = new RelayCommand(QWatchmanEnableToggle);
        QWatchmanPersistenceAction = new RelayCommand(QWatchmanPersistenceToggle);
        QWatchmanRunAction = new RelayCommand(QWatchmanRunToggle);
        QWatchmanResetAction = new RelayCommand<string>(QWatchmanFieldReset);
    }

    public QRosetteEntrance QWatchmanRosette => _qWatchmanRosette;
    public ObservableCollection<QWatchmanField> QWatchmanFieldList { get; } = [];
    public ObservableCollection<string> QWatchmanOptionList { get; } = [];
    public IRelayCommand QWatchmanHideAction { get; }
    public IRelayCommand QWatchmanShowAction { get; }
    public IRelayCommand QWatchmanEnableAction { get; }
    public IRelayCommand QWatchmanPersistenceAction { get; }
    public IRelayCommand QWatchmanRunAction { get; }
    public IRelayCommand<string> QWatchmanResetAction { get; }

    public int QWatchmanOptionIndex
    {
        get => _qWatchmanOptionIndex;
        set
        {
            if (!SetProperty(ref _qWatchmanOptionIndex, value) || _qWatchmanWriting || value < 0) { return; }
            bool lWatchmanMode = QWatchmanModeCheck();
            string? lWatchmanOption = lWatchmanMode
                ? (value < QWatchmanOptionList.Count ? value.ToString(CultureInfo.InvariantCulture) : null)
                : _qWatchmanSheet?.LWatchmanProfiles.ElementAtOrDefault(value);
            if (lWatchmanOption is null) { return; }
            QWatchmanActionApply(_lWatchmanDetector.LWatchmanSettingSelect(
                _qWatchmanTab, _qWatchmanStage, lWatchmanMode ? "mode" : "profile", lWatchmanOption));
        }
    }

    public static QWatchmanEntrance QWatchmanEntranceCreate(
        LWatchmanEntrance lWatchmanDetector,
        QRosetteEntrance? qWatchmanRosette = null, Func<string, string>? lWatchmanPhrase = null) =>
        new(
            lWatchmanDetector,
            qWatchmanRosette ?? QRosetteEntrance.QRosetteEntranceCreate(),
            lWatchmanPhrase);

    public void QWatchmanEntranceOpen()
    {
        if (_qWatchmanOpenFlag) { return; }
        _qWatchmanOpenFlag = true;
        QWatchmanTitle = QWatchmanPhraseRead("Inspector.Header.Title");
        QWatchmanNotice = QWatchmanPhraseRead("Inspector.Empty.Notice");
        QWatchmanHideCaption = QWatchmanPhraseRead("Inspector.Panel.HideTooltip");
        QWatchmanShowCaption = QWatchmanPhraseRead("Inspector.Panel.ShowTooltip");
        QWatchmanEnableCaption = QWatchmanPhraseRead("Inspector.Common.Apply");
        QWatchmanPersistenceCaption = QWatchmanPhraseRead("Inspector.Detect.Persistent");
        QWatchmanRunCaption = QWatchmanPhraseRead("Inspector.Detect.Run");
        QWatchmanOptionCaption = QWatchmanPhraseRead("Inspector.Common.Preset");
        _qWatchmanRosette.QRosetteEntranceOpen(
            new(QWatchmanPhraseRead("Inspector.Step.Blank"), QWatchmanPhraseRead("Terms.Brightness")));
        _qWatchmanRosette.QRosetteEntrancePress += QWatchmanWheelApply;
        _qWatchmanRosette.QRosetteBrightnessAlteration += QWatchmanBrightnessApply;
        QWatchmanCollapseSet(QWatchmanCollapseState);
    }

    public void QWatchmanEntranceClose()
    {
        if (!_qWatchmanOpenFlag) { return; }
        bool lWatchmanWriting = _qWatchmanWriting;
        _qWatchmanWriting = true;
        try
        {
            _qWatchmanOpenFlag = false;
            _qWatchmanRosette.QRosetteEntrancePress -= QWatchmanWheelApply;
            _qWatchmanRosette.QRosetteBrightnessAlteration -= QWatchmanBrightnessApply;
            QWatchmanFieldsClear();
            QWatchmanOptionsClear();
            (_qWatchmanTab, _qWatchmanStage, _qWatchmanSheet) = (Guid.Empty, string.Empty, null);
            _qWatchmanRosette.QRosetteEntranceClose();
        }
        finally { _qWatchmanWriting = lWatchmanWriting; }
    }

    public void QWatchmanCollapseSet(bool lWatchmanFlag)
    {
        QWatchmanCollapseState = lWatchmanFlag;
        QWatchmanCollapseAlteration?.Invoke(lWatchmanFlag);
    }

    internal (Guid, string, LWatchmanView) QWatchmanSelectionDraw(LQuireTitle lWatchmanTitle)
    {
        Guid lWatchmanTab = lWatchmanTitle.LQuireSelection && lWatchmanTitle.LQuireKind == LQuireKind.LQuireKindDivision
            ? lWatchmanTitle.LQuireIdentity : Guid.Empty;
        string lWatchmanStage = lWatchmanTab != Guid.Empty && lWatchmanTab == _qWatchmanTab
            ? _qWatchmanStage : string.Empty;
        return (lWatchmanTab, lWatchmanStage, QWatchmanEntranceDraw(lWatchmanTab, lWatchmanStage));
    }

    internal LWatchmanView QWatchmanEntranceDraw(Guid lWatchmanTab, string lWatchmanStage)
    {
        LWatchmanView lWatchmanView = _lWatchmanDetector.LWatchmanEntranceRead(lWatchmanTab, lWatchmanStage);
        QWatchmanSheetDraw(lWatchmanTab, lWatchmanStage, lWatchmanView.LWatchmanPresence ? lWatchmanView : null);
        return lWatchmanView;
    }

    private void QWatchmanSheetDraw(Guid lWatchmanTab, string lWatchmanStage, LWatchmanView? lWatchmanSheet)
    {
        if (!_qWatchmanOpenFlag || _qWatchmanWriting) { return; }
        _qWatchmanWriting = true;
        try
        {
            (_qWatchmanTab, _qWatchmanStage, _qWatchmanSheet) = (lWatchmanTab, lWatchmanStage, lWatchmanSheet);
            QWatchmanSweepDraw(lWatchmanSheet);
            bool lWatchmanPresence = lWatchmanStage.Length != 0;
            bool lWatchmanColor = lWatchmanPresence && lWatchmanSheet?.LWatchmanColorPresence == true;
            QWatchmanStagePresence = lWatchmanPresence;
            QWatchmanActivation = lWatchmanSheet?.LWatchmanActivation == true;
            QWatchmanColorPresence = lWatchmanColor;
            if (lWatchmanSheet is null || !lWatchmanPresence)
            {
                QWatchmanFieldsClear();
                QWatchmanOptionsClear();
                return;
            }

            if (lWatchmanSheet.LWatchmanColorPresence)
            {
                _qWatchmanRosette.QRosetteBrightnessSet(lWatchmanSheet.LWatchmanBrightness);
                _qWatchmanRosette.QRosetteEntranceShow(_qWatchmanRosette.QRosetteEntrancePlace(
                    lWatchmanSheet.LWatchmanHue, lWatchmanSheet.LWatchmanSaturation));
            }

            QWatchmanProfilesDraw(lWatchmanSheet);
            QWatchmanFieldsSync(lWatchmanSheet.LWatchmanFields);
        }
        finally { _qWatchmanWriting = false; }
    }

    internal void QWatchmanSweepUpdate(Guid lWatchmanTab)
    {
        if (!_qWatchmanOpenFlag || lWatchmanTab != _qWatchmanTab) { return; }
        var lWatchmanView = _lWatchmanDetector.LWatchmanEntranceRead(lWatchmanTab, _qWatchmanStage);
        QWatchmanSweepDraw(lWatchmanView.LWatchmanPresence ? lWatchmanView : null);
    }

    private void QWatchmanSweepDraw(LWatchmanView? lWatchmanSheet)
    {
        bool lWatchmanRunning = lWatchmanSheet?.LWatchmanFractionPresence == true;
        bool lWatchmanFlag = !lWatchmanRunning && lWatchmanSheet?.LWatchmanRestriction == false;
        QWatchmanRunning = lWatchmanRunning;
        QWatchmanProgress = lWatchmanSheet?.LWatchmanFraction ?? 0;
        QWatchmanPersistence = lWatchmanSheet?.LWatchmanPersistence == true;
        QWatchmanBodyAccess = lWatchmanFlag;
        QWatchmanRunCaption = QWatchmanPhraseRead(
            lWatchmanRunning ? "Inspector.Detect.Stop" : "Inspector.Detect.Run");
        QWatchmanRunAccess = lWatchmanRunning || lWatchmanSheet?.LWatchmanReadiness == true;
    }

    private bool QWatchmanModeCheck() => _qWatchmanStage is "blank" or "fade";

    private void QWatchmanProfilesDraw(LWatchmanView lWatchmanSheet)
    {
        QWatchmanOptionCaption = QWatchmanPhraseRead(_qWatchmanStage switch
        {
            "still" => "Inspector.Detector.StillMode",
            "luminance" => "Inspector.Detector.LuminanceMode",
            "volume" => "Inspector.Detector.Metric",
            _ => "Inspector.Common.Preset",
        });
        bool lWatchmanMode = QWatchmanModeCheck();
        if (!lWatchmanMode && lWatchmanSheet.LWatchmanProfiles.Length == 0)
        {
            QWatchmanOptionsClear();
            return;
        }

        string[] lWatchmanOptions = _qWatchmanStage switch
        {
            "blank" => [QWatchmanPhraseRead("Inspector.Blank.Black"), QWatchmanPhraseRead("Inspector.Blank.Color")],
            "fade" => [QWatchmanPhraseRead("Inspector.Fade.All"), QWatchmanPhraseRead("Inspector.Fade.Interior")],
            _ => lWatchmanSheet.LWatchmanProfiles.Select(QWatchmanOptionRead).ToArray(),
        };
        if (QWatchmanOptionList.Count != lWatchmanOptions.Length
            || !QWatchmanOptionList.SequenceEqual(lWatchmanOptions))
        {
            QWatchmanOptionList.Clear();
            foreach (string lWatchmanOption in lWatchmanOptions) { QWatchmanOptionList.Add(lWatchmanOption); }
        }

        _qWatchmanOptionIndex = lWatchmanMode
            ? lWatchmanSheet.LWatchmanMode
            : Array.IndexOf(lWatchmanSheet.LWatchmanProfiles, lWatchmanSheet.LWatchmanProfile);
        OnPropertyChanged(nameof(QWatchmanOptionIndex));
    }

    private string QWatchmanOptionRead(string lWatchmanToken) =>
        (lWatchmanToken.ToLowerInvariant() switch
        {
            "raw" => "Inspector.Detector.StillMode.Discard",
            "treated" => "Inspector.Detector.StillMode.Treat",
            "acceleration" => "Inspector.Detector.LuminanceMode.Fast",
            "standard" => "Inspector.Detector.LuminanceMode.Normal",
            "completeness" => "Inspector.Detector.LuminanceMode.Full",
            "lufs" => "Inspector.Metric.Lufs",
            "rms" => "Inspector.Metric.Rms",
            _ => null,
        }) is { } lWatchmanKey ? QWatchmanPhraseRead(lWatchmanKey) : lWatchmanToken;

    private void QWatchmanFieldsSync(LWatchmanField[] lWatchmanSlots)
    {
        bool lWatchmanParity = QWatchmanFieldList.Count == lWatchmanSlots.Length
            && QWatchmanFieldList.Zip(lWatchmanSlots).All(lWatchmanPair =>
                lWatchmanPair.First.QWatchmanFieldName == lWatchmanPair.Second.LWatchmanName);
        if (!lWatchmanParity)
        {
            QWatchmanFieldsClear();
            foreach (LWatchmanField lWatchmanSlot in lWatchmanSlots)
            {
                var lWatchmanRow = new QWatchmanField { QWatchmanFieldName = lWatchmanSlot.LWatchmanName };
                lWatchmanRow.PropertyChanged += QWatchmanFieldHandle;
                QWatchmanFieldList.Add(lWatchmanRow);
            }
        }

        foreach ((QWatchmanField lWatchmanRow, LWatchmanField lWatchmanSlot) in QWatchmanFieldList.Zip(lWatchmanSlots))
        {
            lWatchmanRow.QWatchmanFieldCaption = QWatchmanCaptionRead(_qWatchmanStage, lWatchmanSlot.LWatchmanName);
            lWatchmanRow.QWatchmanFieldMinimum = lWatchmanSlot.LWatchmanMinimum;
            lWatchmanRow.QWatchmanFieldMaximum = lWatchmanSlot.LWatchmanMaximum;
            lWatchmanRow.QWatchmanFieldValue = lWatchmanSlot.LWatchmanValue;
            lWatchmanRow.QWatchmanFieldInput = lWatchmanSlot.LWatchmanValue.ToString("G", CultureInfo.InvariantCulture);
        }
    }

    private void QWatchmanOptionsClear()
    {
        QWatchmanOptionList.Clear();
        _qWatchmanOptionIndex = -1;
        OnPropertyChanged(nameof(QWatchmanOptionIndex));
    }

    private void QWatchmanFieldsClear()
    {
        foreach (QWatchmanField lWatchmanRow in QWatchmanFieldList)
            lWatchmanRow.PropertyChanged -= QWatchmanFieldHandle;
        QWatchmanFieldList.Clear();
    }

    private void QWatchmanEnableToggle()
    {
        if (_qWatchmanWriting) { return; }
        QWatchmanActionApply(_lWatchmanDetector.LWatchmanEntranceEnable(
            _qWatchmanTab, _qWatchmanStage, !QWatchmanActivation));
        OnPropertyChanged(nameof(QWatchmanActivation));
    }

    private void QWatchmanPersistenceToggle()
    {
        if (_qWatchmanWriting) { return; }
        QWatchmanActionApply(_lWatchmanDetector.LWatchmanEntrancePersist(_qWatchmanTab, !QWatchmanPersistence),
            !QWatchmanPersistence);
        OnPropertyChanged(nameof(QWatchmanPersistence));
    }

    private void QWatchmanRunToggle()
    {
        if (!_qWatchmanWriting)
            QWatchmanActionApply(_lWatchmanDetector.LWatchmanEntranceToggle(_qWatchmanTab), !QWatchmanRunning);
    }

    private void QWatchmanFieldReset(string? lWatchmanName)
    {
        if (!_qWatchmanWriting && !string.IsNullOrEmpty(lWatchmanName))
            QWatchmanActionApply(_lWatchmanDetector.LWatchmanSlotSet(
                _qWatchmanTab, _qWatchmanStage, lWatchmanName, false, 0));
    }

    private void QWatchmanFieldHandle(object? lWatchmanSender, PropertyChangedEventArgs lWatchmanEvent)
    {
        if (_qWatchmanWriting || lWatchmanSender is not QWatchmanField lWatchmanField) { return; }
        if (lWatchmanEvent.PropertyName == nameof(QWatchmanField.QWatchmanFieldValue))
        {
            QWatchmanActionApply(_lWatchmanDetector.LWatchmanSlotSet(
                _qWatchmanTab, _qWatchmanStage, lWatchmanField.QWatchmanFieldName, true,
                lWatchmanField.QWatchmanFieldValue));
        }
        else if (lWatchmanEvent.PropertyName == nameof(QWatchmanField.QWatchmanFieldInput))
        {
            QWatchmanActionApply(_lWatchmanDetector.LWatchmanSlotUpdate(
                _qWatchmanTab, _qWatchmanStage, lWatchmanField.QWatchmanFieldName,
                lWatchmanField.QWatchmanFieldInput));
        }
    }

    private void QWatchmanWheelApply(QRosettePoint lWatchmanPoint)
    {
        if (!_qWatchmanWriting && _qWatchmanSheet?.LWatchmanColorPresence == true)
        {
            (double lWatchmanHue, double lWatchmanSaturation) = _qWatchmanRosette.QRosetteColorRead(lWatchmanPoint);
            QWatchmanActionApply(_lWatchmanDetector.LWatchmanColorAdjust(
                _qWatchmanTab, lWatchmanHue, lWatchmanSaturation, lWatchmanPoint.QRosettePointBrightness));
        }
    }

    private void QWatchmanBrightnessApply(double lWatchmanBrightness)
    {
        if (!_qWatchmanWriting)
            QWatchmanActionApply(_lWatchmanDetector.LWatchmanSlotSet(
                _qWatchmanTab, "blank", "brightness", true, lWatchmanBrightness));
    }

    private void QWatchmanActionApply(LWatchmanReply lWatchmanReply, bool lWatchmanStartFlag = false)
    {
        Guid lWatchmanTab = _qWatchmanTab;
        string lWatchmanStage = _qWatchmanStage;
        var lWatchmanView = QWatchmanEntranceDraw(lWatchmanTab, lWatchmanStage);
        QWatchmanAlteration?.Invoke(lWatchmanTab, lWatchmanStage, lWatchmanView);
        if (!_qWatchmanOpenFlag) { return; }
        if (lWatchmanReply.LWatchmanVerdict == LWatchmanVerdict.LWatchmanFailure)
            QWatchmanFailureAlteration?.Invoke(lWatchmanTab, lWatchmanReply.LWatchmanDetail);
        else if (lWatchmanStartFlag && lWatchmanReply.LWatchmanVerdict == LWatchmanVerdict.LWatchmanRejection)
            QWatchmanFailureAlteration?.Invoke(lWatchmanTab, QWatchmanPhraseRead("Inspector.Detect.StartRefused"));
    }

    private string QWatchmanCaptionRead(string lWatchmanStage, string lWatchmanName) =>
        (lWatchmanName switch
        {
            "minimum" => lWatchmanStage == "blank" ? "Inspector.Blank.Minimum" : "Inspector.Detector.Minimum",
            "coverage" => "Inspector.Blank.Coverage",
            "tolerance" => lWatchmanStage == "blank" ? "Inspector.Blank.Tolerance" : "Inspector.Detector.Tolerance",
            "sensitivity" => "Inspector.Detector.Sensitivity",
            "threshold" => lWatchmanStage == "luminance"
                ? "Inspector.Detector.LuminanceChange" : "Inspector.Detector.Threshold",
            "interval" => lWatchmanStage == "fade" ? "Inspector.Fade.Maximum" : "Inspector.Detector.Window",
            _ => null,
        }) is { } lWatchmanKey ? QWatchmanPhraseRead(lWatchmanKey) : lWatchmanName;

    private string QWatchmanPhraseRead(string lWatchmanKey) => _qWatchmanPhrase?.Invoke(lWatchmanKey) ?? lWatchmanKey;
}
