using System.Collections.ObjectModel;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using Cadroue.Capsule;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment.Kiln;

public sealed partial class QKilnEntrance : ObservableObject
{
    private readonly LRoverEntrance _qKilnRover;
    private readonly LBlueprintEntrance _qKilnBlueprint;
    private readonly QCasementEntrance _qKilnCasement;
    private readonly Func<string, string> _qKilnWord;
    private readonly QKilnResult _qKilnResult;
    private readonly Dictionary<byte, string> _qKilnFields = [];
    private readonly Dictionary<byte, double> _qKilnScales = [];
    private Guid? _qKilnTab;
    private Guid _qKilnKey;
    private LBlueprintReading? _qKilnDraft;
    private byte? _qKilnRunning;
    private bool _qKilnRecovery;
    private int _qKilnSheetIndex;
    private double _qKilnTierValue;
    private bool _qKilnReactivity;
    private string _qKilnSoundStream = "first";

    [ObservableProperty] private QKilnCaption _qKilnCaption = new();
    [ObservableProperty] private QKilnState _qKilnState = new();
    [ObservableProperty] private QKilnStatus _qKilnPictureStatus = new();
    [ObservableProperty] private QKilnStatus _qKilnSoundStatus = new();
    [ObservableProperty] private string _qKilnApplyLabel = string.Empty;
    [ObservableProperty] private bool _qKilnReadyState = true;
    [ObservableProperty] private bool _qKilnOutputDivider;
    [ObservableProperty] private bool _qKilnPictureDivider;
    [ObservableProperty] private double _qKilnTierMaximum = 5;
    [ObservableProperty] private double _qKilnRateMaximum = 120;
    [ObservableProperty] private string? _qKilnTune = "none";

    private QKilnEntrance(
        LRoverEntrance lKilnRover, LBlueprintEntrance lKilnBlueprint, QCasementEntrance lKilnCasement,
        Func<string, string> lKilnWord)
    {
        (_qKilnRover, _qKilnBlueprint, _qKilnCasement, _qKilnWord) =
            (lKilnRover, lKilnBlueprint, lKilnCasement, lKilnWord);
        _qKilnResult = new(() => _qKilnCasement.QCasementEntranceClose(QCasementKind.QCasementResultFrame));
        QKilnApplyAction = new RelayCommand(() => QKilnEntranceAccept(false));
        QKilnAcceptAction = new RelayCommand(() => QKilnEntranceAccept(true));
        QKilnCancelAction = new RelayCommand(QKilnCancelRun);
        QKilnFolderAction = new RelayCommand(QKilnFolderOpen);
        QKilnTokenAction = new RelayCommand<object>(QKilnTokenDispatch);
        QKilnPartAction = new RelayCommand<object>(QKilnPartSelect);
        QKilnHeadAction = new RelayCommand<object>(QKilnHeadSelect);
        QKilnVerifyAction = new RelayCommand<string>(lKilnStream =>
        { if (byte.TryParse(lKilnStream, out byte lKilnIndex)) { QKilnStreamRun(lKilnIndex); } });
        QKilnResultAction = new RelayCommand<string>(lKilnStream =>
        { if (byte.TryParse(lKilnStream, out byte lKilnIndex)) { QKilnStreamShow(lKilnIndex); } });
    }
    public ObservableCollection<QKilnPart> QKilnPartList { get; } = [];
    public ObservableCollection<QKilnToken> QKilnTokenList { get; } = [];
    public ObservableCollection<QKilnOption> QKilnLocationList { get; } = [];
    public ObservableCollection<QKilnOption> QKilnContainerList { get; } = [];
    public ObservableCollection<QKilnOption> QKilnExtensionList { get; } = [];
    public ObservableCollection<QKilnOption> QKilnCollisionList { get; } = [];
    public ObservableCollection<QKilnOption> QKilnPictureBand { get; } = [];
    public ObservableCollection<QKilnOption> QKilnSoundBand { get; } = [];
    public ObservableCollection<QKilnOption> QKilnStreamList { get; } = [];
    public ObservableCollection<QKilnCoder> QKilnPictureList { get; } = [];
    public ObservableCollection<string> QKilnPictureOption { get; } = [];
    public ObservableCollection<QKilnOption> QKilnTuneList { get; } = [];
    public ObservableCollection<QKilnOption> QKilnPixelList { get; } = [];
    public ObservableCollection<QKilnCoder> QKilnSoundList { get; } = [];
    public ObservableCollection<string> QKilnSoundOption { get; } = [];
    public ObservableCollection<QKilnOption> QKilnSpeedList { get; } = [];

    public IRelayCommand QKilnApplyAction { get; }
    public IRelayCommand QKilnAcceptAction { get; }
    public IRelayCommand QKilnCancelAction { get; }
    public IRelayCommand QKilnFolderAction { get; }
    public IRelayCommand QKilnTokenAction { get; }
    public IRelayCommand QKilnPartAction { get; }
    public IRelayCommand QKilnHeadAction { get; }
    public IRelayCommand QKilnVerifyAction { get; }
    public IRelayCommand QKilnResultAction { get; }
    public double QKilnQualityMaximum => QKilnScale.QKilnQualityLimit;
    public double QKilnSpeedMaximum => 8;
    public double QKilnBitrateMaximum => QKilnScale.QKilnBitrateLimit;
    public double QKilnSampleMaximum => 12;
    public double QKilnChannelMaximum => 9;
    public int QKilnSheetIndex
    {
        get => _qKilnSheetIndex;
        set { if (SetProperty(ref _qKilnSheetIndex, value)) { QKilnDividerUpdate(); } }
    }
    public string QKilnPattern
    {
        get => QKilnFieldRead(0);
        set { QKilnFieldSet(0, value); QKilnPartUpdate(); }
    }
    public string? QKilnContainer { get => QKilnFieldRead(1); set => QKilnFieldSet(1, value); }
    public string? QKilnExtension { get => QKilnFieldRead(2); set => QKilnFieldSet(2, value); }
    public string? QKilnCollision { get => QKilnFieldRead(3); set => QKilnFieldSet(3, value); }
    public string QKilnSuffix { get => QKilnFieldRead(4); set => QKilnFieldSet(4, value); }
    public string? QKilnLocationMode { get => QKilnFieldRead(5); set => QKilnFieldSet(5, value); }
    public string QKilnFolderPath { get => QKilnFieldRead(6); set => QKilnFieldSet(6, value); }
    public string? QKilnPictureMode { get => QKilnFieldRead(8); set => QKilnFieldSet(8, value); }
    public string? QKilnPictureCoder { get => QKilnFieldRead(9); set => QKilnFieldSet(9, value); }
    public string? QKilnPictureRate { get => QKilnFieldRead(10); set => QKilnFieldSet(10, value); }
    public string QKilnPictureQuality { get => QKilnFieldRead(11); set => QKilnFieldSet(11, value); }
    public string QKilnWidth { get => QKilnFieldRead(13); set => QKilnFieldSet(13, value); }
    public string QKilnHeight { get => QKilnFieldRead(14); set => QKilnFieldSet(14, value); }
    public string QKilnFramerateValue { get => QKilnFieldRead(15); set => QKilnFieldSet(15, value); }
    public string? QKilnPixelLayout { get => QKilnFieldRead(16); set => QKilnFieldSet(16, value); }
    public string? QKilnSoundMode { get => QKilnFieldRead(18); set => QKilnFieldSet(18, value); }
    public string? QKilnSoundCoder { get => QKilnFieldRead(19); set => QKilnFieldSet(19, value); }
    public string? QKilnSoundRate { get => QKilnFieldRead(20); set => QKilnFieldSet(20, value); }
    public string QKilnSoundQuality { get => QKilnFieldRead(21); set => QKilnFieldSet(21, value); }
    public string? QKilnSoundSpeed { get => QKilnFieldRead(22); set => QKilnFieldSet(22, value); }
    public string QKilnSampleRate { get => QKilnFieldRead(23); set => QKilnFieldSet(23, value); }
    public double QKilnQualityScale { get => QKilnScaleRead(11); set => QKilnScaleSet(11, value); }
    public double QKilnSpeedScale { get => QKilnScaleRead(12); set => QKilnScaleSet(12, value); }
    public double QKilnWidthScale { get => QKilnScaleRead(13); set => QKilnScaleSet(13, value); }
    public double QKilnHeightScale { get => QKilnScaleRead(14); set => QKilnScaleSet(14, value); }
    public double QKilnRateScale { get => QKilnScaleRead(15); set => QKilnScaleSet(15, value); }
    public double QKilnBitrateScale { get => QKilnScaleRead(21); set => QKilnScaleSet(21, value); }
    public double QKilnSampleScale { get => QKilnScaleRead(23); set => QKilnScaleSet(23, value); }
    public double QKilnChannelScale { get => QKilnScaleRead(24); set => QKilnScaleSet(24, value); }
    public bool QKilnReactivity
    {
        get => _qKilnReactivity;
        set { if (SetProperty(ref _qKilnReactivity, value)) { QKilnFieldUpdate(25, true, string.Empty, value); } }
    }
    public double QKilnTierValue
    {
        get => _qKilnTierValue;
        set
        {
            if (!SetProperty(ref _qKilnTierValue, value) || (int)value == 6) { return; }
            (string lKilnWidth, string lKilnHeight) = QKilnScale.QKilnTierRead((int)value);
            QKilnFieldUpdate(13, true, lKilnWidth, false);
            QKilnFieldUpdate(14, true, lKilnHeight, false);
        }
    }
    public string? QKilnSoundStream
    {
        get => _qKilnSoundStream;
        set
        {
            if (value is not null && SetProperty(ref _qKilnSoundStream, value))
            { QKilnFieldUpdate(17, true, string.Empty, value != "exclude"); }
        }
    }

    public static QKilnEntrance QKilnEntranceCreate(
        LRoverEntrance lKilnRover, LBlueprintEntrance lKilnBlueprint, QCasementEntrance lKilnCasement,
        Func<string, string>? lKilnWord = null) =>
        new(lKilnRover, lKilnBlueprint, lKilnCasement, lKilnWord ?? (lKilnKey => lKilnKey));
    public string? QKilnEntranceOpen(Guid lKilnTab)
    {
        string? lKilnNotice = QKilnEntranceRun(lKilnTab);
        if (lKilnNotice is not null) { LIgnitionEntrance.LIgnitionNoticeShow(lKilnNotice); }
        return lKilnNotice;
    }
    internal int QKilnCaret { get; set; } = -1;
    internal int QKilnAnchor { get; set; } = -1;
    internal bool QKilnPatternEdit { get; set; }
    internal Action? QKilnFocus { get; set; }
    internal Action<Func<double, double>>? QKilnRailOffset { get; set; }
    internal Func<string, string> QKilnWord => _qKilnWord;
    public static void QKilnCaretAttach(
        object? lKilnContext, Action lKilnFocus, Action<Func<double, double>> lKilnRailOffset) =>
        QKilnStrip.QKilnCaretAttach(lKilnContext, lKilnFocus, lKilnRailOffset);
    public static void QKilnCaretDetach(object? lKilnContext) => QKilnStrip.QKilnCaretDetach(lKilnContext);
    public static void QKilnBoxHandle(object? lKilnContext, Action lKilnFocus, Action lKilnStamp) =>
        QKilnStrip.QKilnBoxApply(lKilnContext, lKilnFocus, lKilnStamp);
    public static void QKilnKeyHandle(
        object? lKilnContext, string lKilnKey, string lKilnModifier, Action lKilnStamp) =>
        QKilnStrip.QKilnKeyHandle(lKilnContext, lKilnKey, lKilnModifier, lKilnStamp);
    public static void QKilnInputHandle(object? lKilnContext, string lKilnInput, Action lKilnStamp) =>
        QKilnStrip.QKilnInputHandle(lKilnContext, lKilnInput, lKilnStamp);
    public void QKilnTokenInsert(string lKilnToken, string? lKilnCount = null)
    {
        if (_qKilnRecovery || _qKilnDraft is null) { return; }
        if (!QKilnStrip.QKilnTokenApply(this, lKilnToken, lKilnCount))
        { LIgnitionEntrance.LIgnitionNoticeShow(_qKilnWord("Encoder.Refusal.Marker")); }
    }
    public void QKilnStreamUpdate(Guid lKilnKey, byte lKilnStream)
    {
        if (_qKilnKey != lKilnKey) { return; }
        QKilnStreamRead(lKilnStream, false); QKilnStreamRead(lKilnStream == 0 ? (byte)1 : (byte)0, false);
    }
    internal void QKilnPartUpdate() => QKilnStrip.QKilnPartUpdate(this, QKilnFieldRead(0));
    internal void QKilnScaleSync(
        double lKilnTierMaximum, double lKilnTierValue, bool lKilnReactivity,
        double lKilnRateMaximum, double lKilnRateScale, string lKilnStream)
    {
        QKilnRangeSync(lKilnTierMaximum >= QKilnTierMaximum, () => QKilnTierMaximum = lKilnTierMaximum,
            () => _ = SetProperty(ref _qKilnTierValue, lKilnTierValue, nameof(QKilnTierValue)));
        _ = SetProperty(ref _qKilnReactivity, lKilnReactivity, nameof(QKilnReactivity));
        QKilnRangeSync(lKilnRateMaximum >= QKilnRateMaximum, () => QKilnRateMaximum = lKilnRateMaximum,
            () => QKilnScaleWrite(15, lKilnRateScale, nameof(QKilnRateScale)));
        _ = SetProperty(ref _qKilnSoundStream, lKilnStream, nameof(QKilnSoundStream));
    }
    internal bool QKilnScaleWrite(byte lKilnSlot, double lKilnValue, string? lKilnName)
    {
        ref double lKilnCurrent = ref CollectionsMarshal.GetValueRefOrAddDefault(_qKilnScales, lKilnSlot, out _);
        if (lKilnCurrent.Equals(lKilnValue)) { return false; }
        lKilnCurrent = lKilnValue;
        OnPropertyChanged(lKilnName);
        return true;
    }
    internal bool QKilnFieldSync(byte lKilnSlot, string lKilnValue, string? lKilnName, bool lKilnForce = false)
    {
        ref string? lKilnCurrent = ref CollectionsMarshal.GetValueRefOrAddDefault(_qKilnFields, lKilnSlot, out _);
        lKilnCurrent ??= string.Empty;
        if (!lKilnForce && string.Equals(lKilnCurrent, lKilnValue, StringComparison.Ordinal)) { return false; }
        lKilnCurrent = lKilnValue;
        OnPropertyChanged(lKilnName);
        return true;
    }
    private static void QKilnRangeSync(bool lKilnExpansion, Action lKilnCeiling, Action lKilnLevel)
    {
        if (lKilnExpansion) { lKilnCeiling(); lKilnLevel(); }
        else { lKilnLevel(); lKilnCeiling(); }
    }
    private double QKilnScaleRead(byte lKilnSlot) =>
        _qKilnScales.TryGetValue(lKilnSlot, out double lKilnValue) ? lKilnValue : 0;
    private void QKilnScaleSet(byte lKilnSlot, double lKilnValue, [CallerMemberName] string? lKilnName = null)
    {
        if (!QKilnScaleWrite(lKilnSlot, lKilnValue, lKilnName)) { return; }
        QKilnFieldUpdate(lKilnSlot, true, QKilnScale.QKilnSlotFormat(lKilnSlot, lKilnValue), false);
    }
    private void QKilnPartSelect(object? lKilnItem) => QKilnStrip.QKilnPartApply(this, lKilnItem, true);
    private void QKilnHeadSelect(object? lKilnItem) => QKilnStrip.QKilnPartApply(this, lKilnItem, false);
    private void QKilnTokenDispatch(object? lKilnItem)
    {
        if (lKilnItem is QKilnToken lKilnToken)
        {
            QKilnTokenInsert(
                lKilnToken.QKilnTokenKey, lKilnToken.QKilnTokenOperator ? lKilnToken.QKilnTokenCount : null);
        }
        else if (lKilnItem is string lKilnKey) { QKilnTokenInsert(lKilnKey); }
    }
    private string QKilnFieldRead(byte lKilnSlot) =>
        _qKilnFields.TryGetValue(lKilnSlot, out string? lKilnValue) ? lKilnValue : string.Empty;
    private void QKilnFieldSet(byte lKilnSlot, string? lKilnValue, [CallerMemberName] string? lKilnName = null)
    {
        if (lKilnValue is null || !QKilnFieldSync(lKilnSlot, lKilnValue, lKilnName)) { return; }
        string lKilnPayload = lKilnSlot is 13 or 14 or 15 or 23
            && string.Equals(lKilnValue.Trim(), _qKilnWord("Encoder.Sample.Source"), StringComparison.OrdinalIgnoreCase)
            ? string.Empty : lKilnValue;
        QKilnFieldUpdate(lKilnSlot, true, lKilnPayload, lKilnSlot is 8 or 18 && lKilnPayload == "encode");
    }
    private string? QKilnEntranceRun(Guid lKilnTab)
    {
        if (_qKilnTab is { } lKilnCurrentTab)
        {
            if (lKilnCurrentTab != lKilnTab) { return _qKilnWord("Encoder.Opening.OtherTab"); }
            if (_qKilnCasement.QCasementEntranceCheck(QCasementKind.QCasementEncodingFrame))
            {
                _ = _qKilnCasement.QCasementEntranceShow(
                    QCasementKind.QCasementEncodingFrame, this, new QCasementOption());
                return null;
            }
            return _qKilnWord("Encoder.Opening.Busy");
        }
        _qKilnTab = lKilnTab;
        Guid lKilnDraftId = Guid.Empty;
        try
        {
            if (_qKilnBlueprint.LBlueprintDraftOpen(lKilnTab, out lKilnDraftId)
                != LBlueprintVerdict.LBlueprintAcceptance) { return _qKilnWord("Encoder.Opening.Failure"); }
            _qKilnKey = lKilnDraftId;
            return QKilnEntranceShow();
        }
        finally { QKilnEntranceClose(lKilnDraftId); }
    }
    private string? QKilnEntranceShow()
    {
        QKilnSheetIndex = 0;
        QKilnDividerUpdate();
        QKilnCaption = QKilnPanel.QKilnCaptionBuild(_qKilnWord);
        QKilnPanel.QKilnOptionBuild(this, _qKilnWord);
        if (!QKilnDraftUpdate()) { return _qKilnWord("Encoder.Fault.Draft"); }
        _qKilnCasement.QCasementEntranceClose(QCasementKind.QCasementResultFrame);
        return _qKilnCasement.QCasementEntranceShow(
            QCasementKind.QCasementEncodingFrame, this,
            new QCasementOption(true, true, LCellarWindow.LCellarEncodingFrame, false, true))
            ? null : _qKilnWord("Encoder.Fault.Creation");
    }
    private void QKilnEntranceClose(Guid lKilnDraftId)
    {
        if (_qKilnRunning.HasValue) { _ = _qKilnBlueprint.LBlueprintTrialCancel(lKilnDraftId); }
        if (_qKilnRunning is { } lKilnStream && _qKilnResult.QKilnResultStream == lKilnStream)
        { _qKilnCasement.QCasementEntranceClose(QCasementKind.QCasementResultFrame); }
        (_qKilnRunning, _qKilnDraft, _qKilnTab, _qKilnRecovery) = (null, null, null, false);
        QKilnStrip.QKilnCaretReset(this);
        QKilnTune = "none";
        if (lKilnDraftId != Guid.Empty
            && _qKilnBlueprint.LBlueprintDraftClose(lKilnDraftId) != LBlueprintVerdict.LBlueprintAcceptance)
        { LIgnitionEntrance.LIgnitionNoticeShow(_qKilnWord("Encoder.Fault.Release")); }
        _qKilnKey = Guid.Empty;
    }
    private void QKilnDividerUpdate() =>
        (QKilnOutputDivider, QKilnPictureDivider) = (_qKilnSheetIndex > 1, _qKilnSheetIndex == 0);
    private void QKilnFieldUpdate(byte lKilnField, bool lKilnPresence, string lKilnValue, bool lKilnFlag)
    {
        if (_qKilnRecovery || _qKilnDraft is not { } lKilnDraft) { return; }
        _ = QKilnReplyApply(_qKilnBlueprint.LBlueprintDraftUpdate(
            _qKilnKey, lKilnDraft.LBlueprintRevision, lKilnField, lKilnPresence, lKilnValue, lKilnFlag));
    }
    private bool QKilnDraftUpdate(bool lKilnCloseFlag = false)
    {
        LBlueprintReading lKilnReading = _qKilnBlueprint.LBlueprintDraftRead(_qKilnKey);
        _qKilnRecovery = !lKilnReading.LBlueprintPresence
            || lKilnReading.LBlueprintVerdict != LBlueprintVerdict.LBlueprintAcceptance;
        QKilnReadyState = !_qKilnRecovery;
        QKilnApplyLabel = _qKilnWord(_qKilnRecovery ? "Terms.Retry" : "Encoder.Button.Apply");
        if (_qKilnRecovery) { return false; }
        _qKilnDraft = lKilnReading;
        if (lKilnCloseFlag) { _qKilnCasement.QCasementEntranceClose(QCasementKind.QCasementEncodingFrame); }
        if (!lKilnCloseFlag || _qKilnCasement.QCasementEntranceCheck(QCasementKind.QCasementEncodingFrame))
        { QKilnView.QKilnDraftApply(this, lKilnReading, _qKilnWord); }
        QKilnStreamUpdate(_qKilnKey, 0);
        return true;
    }
    private bool QKilnReplyApply(LBlueprintVerdict lKilnVerdict, bool lKilnCloseFlag = false)
    {
        bool lKilnAcceptance = lKilnVerdict == LBlueprintVerdict.LBlueprintAcceptance;
        bool lKilnResult = QKilnDraftUpdate(lKilnCloseFlag && lKilnAcceptance);
        if (!lKilnResult) { LIgnitionEntrance.LIgnitionNoticeShow(_qKilnWord("Encoder.Fault.Draft")); }
        if (lKilnAcceptance) { return lKilnResult; }
        LIgnitionEntrance.LIgnitionNoticeShow(QKilnView.QKilnFaultRead(lKilnVerdict, _qKilnWord));
        return false;
    }
    private void QKilnFolderOpen()
    {
        if (_qKilnRecovery || _qKilnDraft is not { } lKilnDraft) { return; }
        LRoverAnswer lKilnAnswer = _qKilnRover.LRoverEntranceShow(
            _qKilnCasement.QCasementFrameRead(QCasementKind.QCasementEncodingFrame),
            new LRoverSheet(
                LRoverKind.LRoverKindFolder, _qKilnWord("Encoder.Location.Choose"),
                string.Empty, lKilnDraft.LBlueprintFolder, string.Empty, string.Empty));
        if (lKilnAnswer is LRoverSelection lKilnSelection
            && lKilnSelection.LRoverSelectionPaths.FirstOrDefault() is { } lKilnPath)
        { QKilnFieldUpdate(6, true, lKilnPath, false); }
        else if (lKilnAnswer is not LRoverCancellation)
        { LIgnitionEntrance.LIgnitionNoticeShow(_qKilnWord("Encoder.Location.BrowserFailed")); }
    }
    private void QKilnStreamRun(byte lKilnStream)
    {
        if (_qKilnRecovery || _qKilnDraft is not { } lKilnDraft) { return; }
        string lKilnFolder = lKilnDraft.LBlueprintFolder;
        LBlueprintVerdict lKilnVerdict = _qKilnBlueprint.LBlueprintTrialStart(
            _qKilnKey, lKilnStream, !string.IsNullOrWhiteSpace(lKilnFolder), lKilnFolder);
        if (lKilnVerdict != LBlueprintVerdict.LBlueprintAcceptance)
        { LIgnitionEntrance.LIgnitionNoticeShow(QKilnView.QKilnStreamResolve(lKilnVerdict, _qKilnWord)); }
        QKilnStreamRead(lKilnStream, false);
    }
    private void QKilnStreamRead(byte lKilnStream, bool lKilnDetailFlag)
    {
        if (_qKilnDraft is not { } lKilnDraft) { return; }
        LBlueprintTrialReading lKilnTrial = _qKilnBlueprint.LBlueprintTrialRead(_qKilnKey, lKilnStream);
        if (lKilnTrial.LBlueprintRunning) { _qKilnRunning = lKilnStream; }
        else if (_qKilnRunning == lKilnStream) { _qKilnRunning = null; }
        bool lKilnSyncFlag = lKilnDetailFlag || (_qKilnResult.QKilnResultStream == lKilnStream
            && _qKilnCasement.QCasementEntranceCheck(QCasementKind.QCasementResultFrame));
        QKilnView.QKilnResultApply(this, lKilnStream, lKilnTrial, lKilnDraft.LBlueprintRevision,
            _qKilnWord, lKilnSyncFlag, _qKilnResult);
    }
    private void QKilnStreamShow(byte lKilnStream)
    {
        _qKilnResult.QKilnResultStream = lKilnStream;
        QKilnStreamRead(lKilnStream, true);
        _ = _qKilnCasement.QCasementEntranceShow(QCasementKind.QCasementResultFrame, _qKilnResult,
            new QCasementOption(false, true, LCellarWindow.LCellarResultFrame, false, true,
                () => _qKilnResult.QKilnResultStream = null));
    }
    private bool QKilnPatternCommit()
    {
        if (_qKilnRecovery || _qKilnDraft is not { } lKilnDraft) { return false; }
        string lKilnPattern = QKilnFieldRead(0);
        if (!QKilnPatternEdit && string.Equals(lKilnDraft.LBlueprintPattern, lKilnPattern, StringComparison.Ordinal))
        { return true; }
        QKilnPatternEdit = false;
        return QKilnReplyApply(_qKilnBlueprint.LBlueprintDraftUpdate(
            _qKilnKey, lKilnDraft.LBlueprintRevision, 0, true, lKilnPattern, false));
    }
    private void QKilnEntranceAccept(bool lKilnCloseFlag)
    {
        if (_qKilnDraft is null) { return; }
        if (_qKilnRecovery) { if (!lKilnCloseFlag) _ = QKilnDraftUpdate(); return; }
        if (!QKilnPatternCommit() || _qKilnDraft is not { } lKilnDraft) { return; }
        _ = QKilnReplyApply(_qKilnBlueprint.LBlueprintDraftApply(_qKilnKey, lKilnDraft.LBlueprintRevision),
            lKilnCloseFlag);
    }
    private void QKilnCancelRun() => _qKilnCasement.QCasementEntranceClose(QCasementKind.QCasementEncodingFrame);
}
