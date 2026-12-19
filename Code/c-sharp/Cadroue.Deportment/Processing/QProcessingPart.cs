using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QProcessingPart
{
    internal static readonly (string Key, string LabelKey)[] QProcessingAudioStages =
    [
        ("highpass", "Processing.Step.HighPass"),
        ("lowpass", "Processing.Step.LowPass"),
        ("noise", "Processing.Step.NoiseReduction"),
        ("equalizer", "Processing.Step.Equalizer"),
        ("volume", "Processing.Step.Volume"),
        ("normalize", "Processing.Step.Normalize"),
    ];

    internal static readonly Dictionary<string, string> QProcessingAudioTable = QProcessingAudioStages
        .ToDictionary(qProcessingItem => qProcessingItem.Key, qProcessingItem => qProcessingItem.LabelKey,
            StringComparer.Ordinal);

    internal static readonly (string Key, string LabelKey)[] QProcessingSplitStages =
    [
        ("blank", "Processing.Step.Blank"),
        ("fade", "Processing.Step.Fade"),
        ("scene", "Processing.Step.Scene"),
        ("still", "Processing.Step.Still"),
        ("luminance", "Processing.Step.Luminance"),
        ("silence", "Processing.Step.Silence"),
        ("reducedvolume", "Processing.Step.Volume"),
    ];

    internal static IEnumerable<(string, string, bool, bool)> QProcessingEditRead(LRegimenView qProcessingView)
    {
        var qProcessingCapability = qProcessingView.LRegimenCapability;
        var qProcessingColor = qProcessingView.LRegimenColor;
        bool qProcessingVerification = qProcessingView.LRegimenPresence
            && qProcessingCapability.LRegimenVerification == LRegimenVerification.LRegimenVerificationSuccess;
        yield return ("crop", "Processing.Step.Crop",
            qProcessingView.LRegimenCrop.LRegimenCropActivation,
            !qProcessingVerification || qProcessingCapability.LRegimenCropCapability);
        yield return ("whitebalance", "Processing.Step.Whitebalance",
            qProcessingView.LRegimenBalance.LRegimenBalanceActivity,
            !qProcessingVerification || qProcessingCapability.LRegimenBalanceCapability);
        yield return ("exposure", "Processing.Step.Exposure",
            qProcessingColor.LRegimenExposureActivity,
            !qProcessingVerification || qProcessingCapability.LRegimenExposureCapability);
        yield return ("brightness", "Processing.Step.Brightness",
            qProcessingColor.LRegimenBrightnessActivity,
            !qProcessingVerification || qProcessingCapability.LRegimenBrightnessCapability);
        yield return ("contrast", "Processing.Step.Contrast",
            qProcessingColor.LRegimenContrastActivity,
            !qProcessingVerification || qProcessingCapability.LRegimenContrastCapability);
        yield return ("gamma", "Processing.Step.Gamma",
            qProcessingColor.LRegimenColorGamma.LRegimenGammaActivity,
            !qProcessingVerification || qProcessingCapability.LRegimenGammaCapability);
        yield return ("saturation", "Processing.Step.Saturation",
            qProcessingColor.LRegimenSaturationActivity,
            !qProcessingVerification || qProcessingCapability.LRegimenSaturationCapability);
        yield return ("curve", "Processing.Step.Curve",
            qProcessingColor.LRegimenColorCurve.LRegimenCurveActivity,
            !qProcessingVerification || qProcessingCapability.LRegimenCurveCapability);
    }
}
