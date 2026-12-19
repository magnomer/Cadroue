#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LRegimenVerdict : byte
{
    LRegimenRevision = 1,
    LRegimenParity = 2,
    LRegimenRefusalAccess = 3,
    LRegimenRefusalCapability = 4,
    LRegimenRefusalSource = 5,
    LRegimenRefusalInput = 6,
    LRegimenFailure = 7,
    LRegimenPropagation = 8
}

public enum LRegimenSampleStatus : byte
{
    LRegimenSampleValue = 1,
    LRegimenSampleArgument = 2,
    LRegimenSampleRefusal = 3
}

public enum LRegimenHistogramStatus : byte
{
    LRegimenHistogramValue = 1,
    LRegimenHistogramArgument = 2,
    LRegimenHistogramRefusal = 3
}

public readonly record struct LRegimenReply(
    LRegimenVerdict LRegimenVerdict,
    bool LRegimenMarkerPresence,
    Guid LRegimenPointMarker,
    string LRegimenDetail);

public readonly record struct LRegimenSampleReply(
    LRegimenSampleStatus LRegimenStatus,
    byte LRegimenRed,
    byte LRegimenGreen,
    byte LRegimenBlue);

public sealed record LRegimenHistogramReply(
    LRegimenHistogramStatus LRegimenStatus,
    uint[] LRegimenHistogramMaster,
    uint[] LRegimenHistogramRed,
    uint[] LRegimenHistogramGreen,
    uint[] LRegimenHistogramBlue);

public readonly record struct LRegimenCropView(
    uint LRegimenLeftEdge,
    uint LRegimenTopEdge,
    uint LRegimenRightEdge,
    uint LRegimenBottomEdge,
    byte LRegimenCropRotation,
    bool LRegimenHorizontalFlip,
    bool LRegimenVerticalFlip,
    bool LRegimenCropActivation,
    bool LRegimenRatioFixation,
    bool LRegimenRatioTolerance,
    uint LRegimenRatioWidth,
    uint LRegimenRatioHeight);

public readonly record struct LRegimenBalanceView(
    bool LRegimenBalanceActivity,
    byte LRegimenBalanceMethod,
    double LRegimenBalanceSaturation,
    bool LRegimenSamplePresence,
    byte LRegimenSampleRed,
    byte LRegimenSampleGreen,
    byte LRegimenSampleBlue);

public readonly record struct LRegimenGammaView(
    bool LRegimenGammaActivity,
    double LRegimenGammaMaster,
    double LRegimenGammaRed,
    double LRegimenGammaGreen,
    double LRegimenGammaBlue,
    double LRegimenGammaHighlight);

public readonly record struct LRegimenPointView(
    Guid LRegimenPointId,
    double LRegimenPointInput,
    double LRegimenPointOutput);

public sealed record LRegimenCurveView(
    bool LRegimenCurveActivity,
    byte LRegimenCurveChannel,
    LRegimenPointView[] LRegimenCurveMaster,
    LRegimenPointView[] LRegimenCurveRed,
    LRegimenPointView[] LRegimenCurveGreen,
    LRegimenPointView[] LRegimenCurveBlue);

public sealed record LRegimenColorView(
    byte[] LRegimenColorOrder,
    bool LRegimenExposureActivity,
    double LRegimenExposureValue,
    bool LRegimenBrightnessActivity,
    double LRegimenBrightnessValue,
    bool LRegimenContrastActivity,
    double LRegimenContrastValue,
    LRegimenGammaView LRegimenColorGamma,
    bool LRegimenSaturationActivity,
    double LRegimenSaturationValue,
    LRegimenCurveView LRegimenColorCurve);

public enum LRegimenVerification : byte
{
    LRegimenVerificationAbsence = 0,
    LRegimenVerificationProbe = 1,
    LRegimenVerificationDenial = 2,
    LRegimenVerificationFailure = 3,
    LRegimenVerificationSuccess = 4
}

public enum LRegimenDenial : byte
{
    LRegimenDenialAbsence = 0,
    LRegimenDenialExhaustion = 2,
    LRegimenDenialWorker = 3
}

public readonly record struct LRegimenCapabilityView(
    bool LRegimenCropCapability,
    bool LRegimenRotationCapability,
    bool LRegimenFlipCapability,
    bool LRegimenBalanceCapability,
    bool LRegimenExposureCapability,
    bool LRegimenBrightnessCapability,
    bool LRegimenContrastCapability,
    bool LRegimenGammaCapability,
    bool LRegimenSaturationCapability,
    bool LRegimenCurveCapability,
    LRegimenVerification LRegimenVerification,
    LRegimenDenial LRegimenDenial,
    bool LRegimenAutomaticCapability,
    bool LRegimenManualCapability,
    bool LRegimenSampleCapability);

public readonly record struct LRegimenRetentionView(
    bool LRegimenCropRetention,
    bool LRegimenSkipRetention,
    bool LRegimenBalanceRetention,
    bool LRegimenExposureRetention,
    bool LRegimenBrightnessRetention,
    bool LRegimenContrastRetention,
    bool LRegimenGammaRetention,
    bool LRegimenSaturationRetention,
    bool LRegimenCurveRetention);

public sealed record LRegimenView(
    bool LRegimenPresence,
    bool LRegimenPathPresence,
    string LRegimenPath,
    int LRegimenSourceWidth,
    int LRegimenSourceHeight,
    bool LRegimenSourceVideo,
    bool LRegimenAccessGuard,
    bool LRegimenOmission,
    LRegimenCropView LRegimenCrop,
    LRegimenBalanceView LRegimenBalance,
    LRegimenColorView LRegimenColor,
    LRegimenCapabilityView LRegimenCapability,
    LRegimenRetentionView LRegimenRetention);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LRegimenInput
{
    public byte lRegimenKind;
    public byte lRegimenFlag;
    public uint lRegimenCode;
    public uint lRegimenFirstNumber;
    public uint lRegimenSecondNumber;
    public byte* lRegimenTab;
    public byte* lRegimenPoint;
    public char* lRegimenFirstPayload;
    public nuint lRegimenFirstLength;
    public char* lRegimenSecondPayload;
    public nuint lRegimenSecondLength;
    public uint* lRegimenOrder;
    public nuint lRegimenOrderLength;
    public char* lRegimenPathUnits;
    public nuint* lRegimenPathLengths;
    public nuint lRegimenPathCount;
    public int lRegimenCropAbscissa;
    public int lRegimenCropOrdinate;
    public int lRegimenCropWidth;
    public int lRegimenCropHeight;
    public int lRegimenCropAxis;
    public int lRegimenHorizontalAnchor;
    public int lRegimenVerticalAnchor;
    public double lRegimenFirstValue;
    public double lRegimenSecondValue;
}

[StructLayout(LayoutKind.Sequential)]
public struct LRegimenSampleColor
{
    public byte lRegimenSampleRed;
    public byte lRegimenSampleGreen;
    public byte lRegimenSampleBlue;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LRegimenHistogramSnapshot
{
    public uint* lRegimenHistogramMaster;
    public uint* lRegimenHistogramRed;
    public uint* lRegimenHistogramGreen;
    public uint* lRegimenHistogramBlue;
}

[StructLayout(LayoutKind.Sequential)]
public struct LRegimenPointSnapshot
{
    public LIdentityBlock lRegimenPointId;
    public double lRegimenPointInput;
    public double lRegimenPointOutput;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LRegimenSnapshot
{
    public byte lRegimenPresence;
    public byte lRegimenPathPresence;
    public byte lRegimenSourceVideo;
    public byte lRegimenAccessGuard;
    public byte lRegimenOmission;
    public byte lRegimenCropRotation;
    public byte lRegimenHorizontalFlip;
    public byte lRegimenVerticalFlip;
    public byte lRegimenCropActivation;
    public byte lRegimenRatioFixation;
    public byte lRegimenRatioTolerance;
    public byte lRegimenBalanceActivity;
    public byte lRegimenBalanceMethod;
    public byte lRegimenSamplePresence;
    public byte lRegimenSampleRed;
    public byte lRegimenSampleGreen;
    public byte lRegimenSampleBlue;
    public byte lRegimenExposureActivity;
    public byte lRegimenBrightnessActivity;
    public byte lRegimenContrastActivity;
    public byte lRegimenGammaActivity;
    public byte lRegimenSaturationActivity;
    public byte lRegimenCurveActivity;
    public byte lRegimenCurveChannel;
    public byte lRegimenCropCapability;
    public byte lRegimenRotationCapability;
    public byte lRegimenFlipCapability;
    public byte lRegimenBalanceCapability;
    public byte lRegimenExposureCapability;
    public byte lRegimenBrightnessCapability;
    public byte lRegimenContrastCapability;
    public byte lRegimenGammaCapability;
    public byte lRegimenSaturationCapability;
    public byte lRegimenCurveCapability;
    public byte lRegimenCropRetention;
    public byte lRegimenSkipRetention;
    public byte lRegimenBalanceRetention;
    public byte lRegimenExposureRetention;
    public byte lRegimenBrightnessRetention;
    public byte lRegimenContrastRetention;
    public byte lRegimenGammaRetention;
    public byte lRegimenSaturationRetention;
    public byte lRegimenCurveRetention;
    public int lRegimenSourceWidth;
    public int lRegimenSourceHeight;
    public uint lRegimenLeftEdge;
    public uint lRegimenTopEdge;
    public uint lRegimenRightEdge;
    public uint lRegimenBottomEdge;
    public uint lRegimenRatioWidth;
    public uint lRegimenRatioHeight;
    public double lRegimenBalanceSaturation;
    public double lRegimenExposureValue;
    public double lRegimenBrightnessValue;
    public double lRegimenContrastValue;
    public double lRegimenGammaMaster;
    public double lRegimenGammaRed;
    public double lRegimenGammaGreen;
    public double lRegimenGammaBlue;
    public double lRegimenGammaHighlight;
    public double lRegimenSaturationValue;
    public byte* lRegimenPathBytes;
    public nuint lRegimenPathLength;
    public byte* lRegimenColorOrder;
    public nuint lRegimenOrderLength;
    public LRegimenPointSnapshot* lRegimenCurveMaster;
    public nuint lRegimenMasterLength;
    public LRegimenPointSnapshot* lRegimenCurveRed;
    public nuint lRegimenRedLength;
    public LRegimenPointSnapshot* lRegimenCurveGreen;
    public nuint lRegimenGreenLength;
    public LRegimenPointSnapshot* lRegimenCurveBlue;
    public nuint lRegimenBlueLength;
    public LRegimenVerification lRegimenVerification;
    public LRegimenDenial lRegimenDenial;
    public byte lRegimenAutomaticCapability;
    public byte lRegimenManualCapability;
    public byte lRegimenSampleCapability;
}
