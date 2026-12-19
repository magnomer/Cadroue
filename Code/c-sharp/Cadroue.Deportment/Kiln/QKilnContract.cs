using CommunityToolkit.Mvvm.ComponentModel;

namespace Cadroue.Deportment.Kiln;

public enum QKilnPartKind
{
    QKilnPartSpan,
    QKilnPartChip,
    QKilnPartBackspace,
    QKilnPartEraser,
    QKilnPartCaret,
}

public sealed record QKilnOption(
    string QKilnOptionKey,
    string QKilnOptionLabel);

public sealed record QKilnCoder(
    string QKilnCoderKey,
    string QKilnCoderHead,
    string QKilnCoderToken,
    bool QKilnCoderBadge);

public sealed record QKilnPart(
    QKilnPartKind QKilnPartKind,
    string QKilnPartBody = "",
    string QKilnPartLabel = "",
    string QKilnPartCount = "",
    bool QKilnPartRange = false,
    int QKilnPartHead = 0,
    int QKilnPartEnd = 0);

public sealed partial class QKilnToken : ObservableObject
{
    [ObservableProperty] private string _qKilnTokenCount;

    public QKilnToken(
        string qKilnTokenKey,
        string qKilnTokenLabel,
        bool qKilnTokenOperator = false,
        string qKilnTokenPrompt = "",
        string qKilnTokenCount = "1")
    {
        QKilnTokenKey = qKilnTokenKey;
        QKilnTokenLabel = qKilnTokenLabel;
        QKilnTokenOperator = qKilnTokenOperator;
        QKilnTokenPrompt = qKilnTokenPrompt;
        _qKilnTokenCount = qKilnTokenCount;
    }

    public string QKilnTokenKey { get; }

    public string QKilnTokenLabel { get; }

    public bool QKilnTokenOperator { get; }

    public string QKilnTokenPrompt { get; }
}

public sealed record QKilnStatus(
    bool QKilnStatusGuard = true,
    bool QKilnStatusResult = false,
    bool QKilnStatusMeter = false,
    string QKilnStatusFault = "");

public sealed record QKilnState(
    string QKilnLocationStatus = "",
    string QKilnFolderCaption = "",
    bool QKilnFolderState = false,
    bool QKilnPickerState = false,
    string QKilnFormatStatus = "",
    string QKilnSuffixCaption = "",
    bool QKilnSuffixState = false,
    bool QKilnPicturePanel = false,
    string QKilnQualityCaption = "",
    string QKilnQualityHint = "",
    string QKilnCoderNotice = "",
    string QKilnSpeedCaption = "",
    string QKilnSpeedReadout = "",
    bool QKilnTuneState = false,
    string QKilnTierReadout = "",
    string QKilnTierHint = "",
    bool QKilnDimensionState = false,
    bool QKilnWidthSource = true,
    bool QKilnHeightSource = true,
    string QKilnWidthCaption = "",
    string QKilnHeightCaption = "",
    bool QKilnRateSource = true,
    string QKilnRateHint = "",
    string QKilnPictureNotice = "",
    bool QKilnSoundInclusion = true,
    bool QKilnSoundPanel = false,
    string QKilnBitrateCaption = "",
    string QKilnBitrateHint = "",
    string QKilnAudioNotice = "",
    bool QKilnAudioSpeed = false,
    string QKilnAudioCaption = "",
    bool QKilnSampleSource = true,
    string QKilnSampleHint = "",
    string QKilnChannelReadout = "",
    string QKilnChannelHint = "",
    string QKilnSoundNotice = "");

public sealed record QKilnCaption(
    string QKilnTitle = "",
    string QKilnAcceptLabel = "",
    string QKilnCancelLabel = "",
    string QKilnOutputHeader = "",
    string QKilnPictureHeader = "",
    string QKilnSoundHeader = "",
    string QKilnNameLabel = "",
    string QKilnElementLabel = "",
    string QKilnLocationLabel = "",
    string QKilnFolderTip = "",
    string QKilnChooseLabel = "",
    string QKilnContainerLabel = "",
    string QKilnExtensionLabel = "",
    string QKilnCollisionLabel = "",
    string QKilnPictureMode = "",
    string QKilnPictureCoder = "",
    string QKilnPictureControl = "",
    string QKilnSoundMode = "",
    string QKilnSoundCoder = "",
    string QKilnSoundControl = "",
    string QKilnVerifyLabel = "",
    string QKilnResultLabel = "",
    string QKilnTuneLabel = "",
    string QKilnResolutionLabel = "",
    string QKilnOrientationLabel = "",
    string QKilnReactiveLabel = "",
    string QKilnFramerateLabel = "",
    string QKilnPixelLabel = "",
    string QKilnStreamLabel = "",
    string QKilnSampleLabel = "",
    string QKilnChannelLabel = "");
