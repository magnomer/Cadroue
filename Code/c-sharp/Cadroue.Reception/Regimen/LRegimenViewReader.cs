#nullable enable

using System;

namespace Cadroue.Reception;

internal static class LRegimenViewReader
{
    internal static unsafe LRegimenView LRegimenViewRead(
        in LRegimenSnapshot lRegimenData,
        string lRegimenPath,
        LRegimenPointView[] lRegimenCurveMaster,
        LRegimenPointView[] lRegimenCurveRed,
        LRegimenPointView[] lRegimenCurveGreen,
        LRegimenPointView[] lRegimenCurveBlue)
    {
        ReadOnlySpan<byte> lRegimenOrderSpan =
            new(lRegimenData.lRegimenColorOrder, int.CreateChecked(lRegimenData.lRegimenOrderLength));
        return new LRegimenView(
            lRegimenData.lRegimenPresence != 0,
            lRegimenData.lRegimenPathPresence != 0,
            lRegimenPath,
            lRegimenData.lRegimenSourceWidth,
            lRegimenData.lRegimenSourceHeight,
            lRegimenData.lRegimenSourceVideo != 0,
            lRegimenData.lRegimenAccessGuard != 0,
            lRegimenData.lRegimenOmission != 0,
            new LRegimenCropView(
                lRegimenData.lRegimenLeftEdge,
                lRegimenData.lRegimenTopEdge,
                lRegimenData.lRegimenRightEdge,
                lRegimenData.lRegimenBottomEdge,
                lRegimenData.lRegimenCropRotation,
                lRegimenData.lRegimenHorizontalFlip != 0,
                lRegimenData.lRegimenVerticalFlip != 0,
                lRegimenData.lRegimenCropActivation != 0,
                lRegimenData.lRegimenRatioFixation != 0,
                lRegimenData.lRegimenRatioTolerance != 0,
                lRegimenData.lRegimenRatioWidth,
                lRegimenData.lRegimenRatioHeight),
            new LRegimenBalanceView(
                lRegimenData.lRegimenBalanceActivity != 0,
                lRegimenData.lRegimenBalanceMethod,
                lRegimenData.lRegimenBalanceSaturation,
                lRegimenData.lRegimenSamplePresence != 0,
                lRegimenData.lRegimenSampleRed,
                lRegimenData.lRegimenSampleGreen,
                lRegimenData.lRegimenSampleBlue),
            new LRegimenColorView(
                lRegimenOrderSpan.ToArray(),
                lRegimenData.lRegimenExposureActivity != 0,
                lRegimenData.lRegimenExposureValue,
                lRegimenData.lRegimenBrightnessActivity != 0,
                lRegimenData.lRegimenBrightnessValue,
                lRegimenData.lRegimenContrastActivity != 0,
                lRegimenData.lRegimenContrastValue,
                new LRegimenGammaView(
                    lRegimenData.lRegimenGammaActivity != 0,
                    lRegimenData.lRegimenGammaMaster,
                    lRegimenData.lRegimenGammaRed,
                    lRegimenData.lRegimenGammaGreen,
                    lRegimenData.lRegimenGammaBlue,
                    lRegimenData.lRegimenGammaHighlight),
                lRegimenData.lRegimenSaturationActivity != 0,
                lRegimenData.lRegimenSaturationValue,
                new LRegimenCurveView(
                    lRegimenData.lRegimenCurveActivity != 0,
                    lRegimenData.lRegimenCurveChannel,
                    lRegimenCurveMaster,
                    lRegimenCurveRed,
                    lRegimenCurveGreen,
                    lRegimenCurveBlue)),
            new LRegimenCapabilityView(
                lRegimenData.lRegimenCropCapability != 0,
                lRegimenData.lRegimenRotationCapability != 0,
                lRegimenData.lRegimenFlipCapability != 0,
                lRegimenData.lRegimenBalanceCapability != 0,
                lRegimenData.lRegimenExposureCapability != 0,
                lRegimenData.lRegimenBrightnessCapability != 0,
                lRegimenData.lRegimenContrastCapability != 0,
                lRegimenData.lRegimenGammaCapability != 0,
                lRegimenData.lRegimenSaturationCapability != 0,
                lRegimenData.lRegimenCurveCapability != 0,
                lRegimenData.lRegimenVerification,
                lRegimenData.lRegimenDenial,
                lRegimenData.lRegimenAutomaticCapability != 0,
                lRegimenData.lRegimenManualCapability != 0,
                lRegimenData.lRegimenSampleCapability != 0),
            new LRegimenRetentionView(
                lRegimenData.lRegimenCropRetention != 0,
                lRegimenData.lRegimenSkipRetention != 0,
                lRegimenData.lRegimenBalanceRetention != 0,
                lRegimenData.lRegimenExposureRetention != 0,
                lRegimenData.lRegimenBrightnessRetention != 0,
                lRegimenData.lRegimenContrastRetention != 0,
                lRegimenData.lRegimenGammaRetention != 0,
                lRegimenData.lRegimenSaturationRetention != 0,
                lRegimenData.lRegimenCurveRetention != 0));
    }
}
