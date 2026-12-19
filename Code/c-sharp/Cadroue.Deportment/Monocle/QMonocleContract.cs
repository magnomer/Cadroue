using System.Collections.ObjectModel;
using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment;

public sealed partial class QMonocleOption : ObservableObject
{
    public string QMonocleCode { get; set; } = string.Empty;
    [ObservableProperty] private string _qMonocleCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleAccess = true;
}

public sealed partial class QMonocleField : ObservableObject
{
    [ObservableProperty] private string _qMonocleSlot = string.Empty;
    [ObservableProperty] private string _qMonocleCaption = string.Empty;
    [ObservableProperty] private string _qMonocleUnit = string.Empty;
    [ObservableProperty] private double _qMonocleMinimum;
    [ObservableProperty] private double _qMonocleMaximum;
    [ObservableProperty] private double _qMonocleIncrement = 1;
    public double QMonocleOrigin { get; set; }
    [ObservableProperty] private double _qMonocleValue;
    [ObservableProperty] private string _qMonocleInput = string.Empty;
    [ObservableProperty] private bool _qMonocleDiscreteFlag;
    [ObservableProperty] private double _qMonocleStride = 1;
}

public sealed partial class QMonocleBand : ObservableObject
{
    [ObservableProperty] private int _qMonocleIndex;
    [ObservableProperty] private string _qMonocleFrequency = string.Empty;
    [ObservableProperty] private double _qMonocleGain;
    [ObservableProperty] private string _qMonocleGainInput = string.Empty;
    [ObservableProperty] private string _qMonocleRemoveCaption = string.Empty;
}

public sealed record QMonocleDot(
    double QMonocleDotAbscissa,
    double QMonocleDotOrdinate,
    double QMonocleDotSize,
    bool QMonocleDotSelection);

public sealed partial class QMonocleCurveState : ObservableObject
{
    [ObservableProperty] private bool _qMonocleAccess;
    [ObservableProperty] private string _qMonocleChannelCaption = string.Empty;
    [ObservableProperty] private int _qMonocleChannelIndex = -1;
    [ObservableProperty] private string _qMonocleHistogramPath = string.Empty;
    [ObservableProperty] private string _qMonocleCurvePath = string.Empty;
    [ObservableProperty] private string _qMonocleInputCaption = string.Empty;
    [ObservableProperty] private string _qMonocleInputValue = string.Empty;
    [ObservableProperty] private bool _qMonocleInputAccess;
    [ObservableProperty] private string _qMonocleOutputCaption = string.Empty;
    [ObservableProperty] private string _qMonocleOutputValue = string.Empty;
    [ObservableProperty] private bool _qMonocleOutputAccess;
    [ObservableProperty] private string _qMonocleDeleteCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleDeleteAccess;
    [ObservableProperty] private string _qMonocleClearCaption = string.Empty;
    [ObservableProperty] private string _qMonocleResetCaption = string.Empty;

    public ObservableCollection<QMonocleOption> QMonocleChannelList { get; } = [];
    public ObservableCollection<QMonocleDot> QMonocleDotList { get; } = [];
}

public sealed partial class QMonocleBalanceState : ObservableObject
{
    [ObservableProperty] private string _qMonocleMethodCaption = string.Empty;
    [ObservableProperty] private int _qMonocleMethodIndex = -1;
    [ObservableProperty] private bool _qMonocleMethodAccess;
    [ObservableProperty] private string _qMonocleScaleCaption = string.Empty;
    [ObservableProperty] private double _qMonocleScaleValue;
    [ObservableProperty] private string _qMonocleScaleInput = string.Empty;
    [ObservableProperty] private bool _qMonocleScaleAccess;
    [ObservableProperty] private string _qMonocleGreyCaption = string.Empty;
    [ObservableProperty] private string _qMonocleGreyTip = string.Empty;
    [ObservableProperty] private bool _qMonocleGreyAccess;
    [ObservableProperty] private string _qMonocleWhiteTip = string.Empty;
    [ObservableProperty] private bool _qMonocleWhiteAccess;
    [ObservableProperty] private string _qMonocleSwatch = "#00000000";
    [ObservableProperty] private string _qMonocleSampleCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleWheelAccess;
    [ObservableProperty] private string _qMonocleNotice = string.Empty;
    [ObservableProperty] private string _qMonocleResetCaption = string.Empty;
    [ObservableProperty] private string _qMonocleResetTip = string.Empty;
    [ObservableProperty] private bool _qMonocleResetAccess;

    public ObservableCollection<QMonocleOption> QMonocleMethodList { get; } = [];
}

public sealed partial class QMonocleToneState : ObservableObject
{
    [ObservableProperty] private bool _qMonocleSkipPresence;
    [ObservableProperty] private string _qMonocleSkipNotice = string.Empty;
    [ObservableProperty] private bool _qMonocleFieldAccess;
    [ObservableProperty] private bool _qMonocleResetPresence;
    [ObservableProperty] private string _qMonocleResetCaption = string.Empty;
    [ObservableProperty] private string _qMonocleResetTip = string.Empty;
    [ObservableProperty] private bool _qMonocleResetAccess;
    [ObservableProperty] private string _qMonocleNotice = string.Empty;

    public ObservableCollection<QMonocleField> QMonocleFieldList { get; } = [];
}

public sealed partial class QMonocleCropState : ObservableObject
{
    [ObservableProperty] private bool _qMonocleStackAccess;
    [ObservableProperty] private string _qMonocleDrawCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleDrawing;
    [ObservableProperty] private bool _qMonocleDrawAccess;
    [ObservableProperty] private string _qMonocleDrawTip = string.Empty;
    [ObservableProperty] private string _qMonocleFlipCaption = string.Empty;
    [ObservableProperty] private string _qMonocleHorizontalCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleHorizontalState;
    [ObservableProperty] private string _qMonocleVerticalCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleVerticalState;
    [ObservableProperty] private bool _qMonocleFlipAccess;
    [ObservableProperty] private string _qMonocleRotateCaption = string.Empty;
    [ObservableProperty] private int _qMonocleRotateIndex = -1;
    [ObservableProperty] private bool _qMonocleRotateAccess;
    [ObservableProperty] private string _qMonocleTopCaption = string.Empty;
    [ObservableProperty] private string _qMonocleLeftCaption = string.Empty;
    [ObservableProperty] private string _qMonocleRightCaption = string.Empty;
    [ObservableProperty] private string _qMonocleBottomCaption = string.Empty;
    [ObservableProperty] private string _qMonocleTopInput = "0";
    [ObservableProperty] private string _qMonocleLeftInput = "0";
    [ObservableProperty] private string _qMonocleRightInput = "0";
    [ObservableProperty] private string _qMonocleBottomInput = "0";
    [ObservableProperty] private bool _qMonocleEdgeAccess;
    [ObservableProperty] private string _qMonocleResolution = "—";
    [ObservableProperty] private string _qMonocleResolutionTip = string.Empty;
    [ObservableProperty] private string _qMonocleResetCaption = string.Empty;
    [ObservableProperty] private string _qMonocleResetTip = string.Empty;
    [ObservableProperty] private bool _qMonocleResetAccess;
    [ObservableProperty] private string _qMonocleRatioCaption = string.Empty;
    [ObservableProperty] private int _qMonocleRatioIndex = -1;
    [ObservableProperty] private string _qMonocleRatioWidth = "0";
    [ObservableProperty] private string _qMonocleRatioHeight = "0";
    [ObservableProperty] private string _qMonocleFixedCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleFixedState;
    [ObservableProperty] private string _qMonocleLenientCaption = string.Empty;
    [ObservableProperty] private string _qMonocleLenientTip = string.Empty;
    [ObservableProperty] private bool _qMonocleLenientState;
    [ObservableProperty] private bool _qMonocleLenientAccess;
    [ObservableProperty] private string _qMonocleRatioNotice = string.Empty;

    public ObservableCollection<QMonocleOption> QMonocleRotateList { get; } = [];
    public ObservableCollection<QMonocleOption> QMonocleRatioList { get; } = [];
}

public sealed partial class QMonocleGestureState : ObservableObject
{
    [ObservableProperty] private bool _qMonoclePresence;
    [ObservableProperty] private double _qMonocleAbscissa;
    [ObservableProperty] private double _qMonocleOrdinate;
    [ObservableProperty] private double _qMonocleCanvasWidth;
    [ObservableProperty] private double _qMonocleCanvasHeight;
    [ObservableProperty] private bool _qMonocleFramePresence;
    [ObservableProperty] private double _qMonocleFrameAbscissa;
    [ObservableProperty] private double _qMonocleFrameOrdinate;
    [ObservableProperty] private double _qMonocleFrameWidth;
    [ObservableProperty] private double _qMonocleFrameHeight;
}

public sealed partial class QMonocleAudioState : ObservableObject
{
    [ObservableProperty] private bool _qMonocleStackAccess;
    [ObservableProperty] private bool _qMonocleSkipPresence;
    [ObservableProperty] private string _qMonocleSkipNotice = string.Empty;
    [ObservableProperty] private bool _qMonocleModePresence;
    [ObservableProperty] private string _qMonocleModeCaption = string.Empty;
    [ObservableProperty] private int _qMonocleModeIndex = -1;
    [ObservableProperty] private bool _qMonocleProfilePresence;
    [ObservableProperty] private string _qMonocleProfileCaption = string.Empty;
    [ObservableProperty] private int _qMonocleProfileIndex = -1;
    [ObservableProperty] private bool _qMonocleOptionPresence;
    [ObservableProperty] private string _qMonocleOptionCaption = string.Empty;
    [ObservableProperty] private int _qMonocleOptionIndex = -1;
    [ObservableProperty] private bool _qMonocleFlagPresence;
    [ObservableProperty] private string _qMonocleFlagCaption = string.Empty;
    [ObservableProperty] private bool _qMonocleFlagState;
    [ObservableProperty] private bool _qMonocleEqualizerPresence;
    [ObservableProperty] private string _qMonocleAddCaption = string.Empty;
    [ObservableProperty] private string _qMonocleNotice = string.Empty;
    [ObservableProperty] private bool _qMonocleAlertPresence;
    [ObservableProperty] private string _qMonocleAlertNotice = string.Empty;

    public ObservableCollection<QMonocleOption> QMonocleModeList { get; } = [];
    public ObservableCollection<QMonocleOption> QMonocleProfileList { get; } = [];
    public ObservableCollection<QMonocleOption> QMonocleOptionList { get; } = [];
    public ObservableCollection<QMonocleField> QMonocleFieldList { get; } = [];
    public ObservableCollection<QMonocleBand> QMonocleBandList { get; } = [];
}
