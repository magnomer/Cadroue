using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QTroupeOption : ObservableObject
{
    [ObservableProperty] private bool _qTroupeOptionState;

    public QTroupeOption(string qTroupeOptionKey, string qTroupeOptionLabel, bool qTroupeOptionState = true)
    {
        QTroupeOptionKey = qTroupeOptionKey;
        QTroupeOptionLabel = qTroupeOptionLabel;
        _qTroupeOptionState = qTroupeOptionState;
    }

    public string QTroupeOptionKey { get; }

    public string QTroupeOptionLabel { get; }
}

public sealed partial class QTroupeEngine : ObservableObject
{
    [ObservableProperty] private string _qTroupeFlyleafLabel = string.Empty;
    [ObservableProperty] private string _qTroupeSystemLabel = string.Empty;
    [ObservableProperty] private bool _qTroupeFlyleafRunning;
    [ObservableProperty] private bool _qTroupeFlyleafState = true;
    [ObservableProperty] private double _qTroupeFlyleafRatio;
    [ObservableProperty] private bool _qTroupeSystemRunning;
    [ObservableProperty] private bool _qTroupeSystemState = true;
    [ObservableProperty] private double _qTroupeSystemRatio;
}

public sealed class QTroupeTabItem : ObservableObject
{
    private readonly Action _qTroupeTabAction;
    private bool _qTroupeTabState;

    public QTroupeTabItem(string qTroupeTabKey, string qTroupeTabLabel, bool qTroupeTabState, Action qTroupeTabAction)
    {
        QTroupeTabKey = qTroupeTabKey;
        QTroupeTabLabel = qTroupeTabLabel;
        _qTroupeTabState = qTroupeTabState;
        _qTroupeTabAction = qTroupeTabAction;
    }

    public string QTroupeTabKey { get; }

    public string QTroupeTabLabel { get; }

    public bool QTroupeTabState
    {
        get => _qTroupeTabState;
        set
        {
            if (SetProperty(ref _qTroupeTabState, value)) { _qTroupeTabAction(); }
        }
    }
}

public sealed record QTroupePaletteItem(
    string QTroupePaletteKey,
    string QTroupePaletteLabel,
    string[] QTroupePaletteSwatch,
    bool QTroupePaletteRemoval,
    bool QTroupePaletteStock,
    string QTroupePaletteTip);

public sealed record QTroupePlate(
    string QTroupeStartupPlate = "",
    string QTroupeConfirmPlate = "",
    string QTroupeRelayPlate = "",
    string QTroupeLayoutPlate = "",
    string QTroupeLanguagePlate = "",
    string QTroupeMediaPlate = "",
    string QTroupeFolderPlate = "",
    string QTroupeRecordPlate = "",
    string QTroupeFilePlate = "",
    string QTroupePreviewPlate = "",
    string QTroupeAutoplayPlate = "",
    string QTroupeVolumePlate = "",
    string QTroupeWheelPlate = "",
    string QTroupeDragPlate = "",
    string QTroupeOrderPlate = "",
    string QTroupeSpacingPlate = "",
    string QTroupeDelayPlate = "",
    string QTroupeOverlapPlate = "",
    string QTroupeWavePlate = "",
    string QTroupePalettePlate = "",
    string QTroupeFailurePlate = "",
    string QTroupePriorityPlate = "");

public sealed record QTroupeNotice(
    string QTroupeConfirmNotice = "",
    string QTroupeRelayNotice = "",
    string QTroupeLastLabel = "",
    string QTroupeActionLabel = "",
    string QTroupeRelayField = "",
    string QTroupeSizeLabel = "",
    string QTroupeCleanupField = "",
    string QTroupeCleanupNotice = "",
    string QTroupeFileScope = "",
    string QTroupeEngineNotice = "",
    string QTroupeAutoplayField = "",
    string QTroupeWheelField = "",
    string QTroupeDragField = "",
    string QTroupeMinimumLabel = "",
    string QTroupeDelayField = "",
    string QTroupeDelayNotice = "",
    string QTroupeOverlapField = "",
    string QTroupeWaveField = "",
    string QTroupeWaveNotice = "",
    string QTroupeLoadTip = "",
    string QTroupeSaveTip = "",
    string QTroupeRemoveTip = "",
    string QTroupeFailureField = "",
    string QTroupeRetryField = "");

public sealed record QTroupeCaption(
    string QTroupeTitle = "",
    string QTroupeApplyLabel = "",
    string QTroupeSaveLabel = "",
    string QTroupeCancelLabel = "",
    string QTroupePickerLabel = "",
    string QTroupeOpenLabel = "",
    string QTroupeCheckLabel = "",
    string QTroupeClearLabel = "",
    string QTroupeResetLabel = "",
    string QTroupeDeleteLabel = "",
    string QTroupeGeneralHeader = "",
    string QTroupeSystemHeader = "",
    string QTroupePlaybackHeader = "",
    string QTroupeTimelineHeader = "",
    string QTroupeWorkHeader = "",
    string QTroupeLocationLabel = "",
    string QTroupeStartupLabel = "",
    string QTroupeTabsLabel = "",
    string QTroupeLayoutLabel = "",
    string QTroupeLanguageLabel = "",
    string QTroupeMaintenanceCaption = "",
    string QTroupeDaysLabel = "",
    string QTroupeEngineLabel = "",
    string QTroupeVolumeLabel = "",
    string QTroupeLevelLabel = "",
    string QTroupeOrderLabel = "",
    string QTroupePaletteLabel = "",
    string QTroupeLimitLabel = "",
    string QTroupeFormatLabel = "",
    string QTroupeFrameLabel = "",
    string QTroupeWaveLabel = "",
    string QTroupeResumeLabel = "",
    string QTroupeConfirmationLabel = "",
    string QTroupeRelayLabel = "",
    string QTroupeCleanupLabel = "",
    string QTroupeAutoplayLabel = "",
    string QTroupeDragLabel = "",
    string QTroupeOverlapLabel = "",
    string QTroupeGraphLabel = "",
    string QTroupeFailureLabel = "",
    string QTroupeRetryLabel = "");
