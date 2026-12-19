using System.Collections.ObjectModel;

namespace Cadroue.Deportment;

internal static class QMonocleSound
{
    private static readonly (
        string Code, string Caption, double Frequency, double Stages, double Poles, double Resonance)[]
        QMonocleHighpassProfiles =
        [
            ("Rumble", "Rumble", 30, 2, 2, 0.707),
            ("Wind", "Wind", 60, 4, 2, 0.707),
            ("Voice", "Voice", 80, 2, 2, 0.707),
            ("SpeechTight", "Speech (tight)", 100, 4, 2, 0.707),
            ("Tighten", "Tighten", 200, 2, 2, 0.707),
        ];

    private static readonly (
        string Code, string Caption, double Frequency, double Stages, double Poles, double Resonance)[]
        QMonocleLowpassProfiles =
        [
            ("Airtame", "Air tame", 16000, 2, 2, 0.707),
            ("Soften", "Soften", 10000, 2, 2, 0.707),
            ("Warm", "Warm", 8000, 3, 2, 0.707),
            ("AmRadio", "AM radio", 5000, 4, 2, 0.707),
            ("Telephone", "Telephone", 3400, 4, 2, 0.707),
        ];

    private static readonly (double, double, double, double)[] QMonocleDynamicProfiles =
        [(500, 31, 4, 0), (500, 31, 10, 0), (250, 15, 12, 5), (100, 7, 20, 10), (750, 51, 6, 0)];

    private static readonly (double, double, double)[] QMonocleLoudnessProfiles =
    [
        (-10, -1, 7), (-14, -1, 11), (-16, -1.5, 7), (-18, -1.5, 11),
        (-20, -2, 7), (-21, -2, 8), (-23, -1, 15), (-24, -2, 15), (-27, -2, 20),
    ];

    private static readonly double[] QMonocleEqualizerGrid = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];

    private static readonly int[][] QMonocleEqualizerProfiles =
    [
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [5, 5, 4, 2, 0, 0, 0, 0, 0, 0],
        [-2, -2, -1, 0, 0, 1, 2, 3, 4, 4],
        [1, 2, 3, 3, 1, 0, -1, -2, -2, -1],
        [4, 4, 3, 1, 0, -1, 0, 2, 3, 4],
        [-4, -3, -2, -1, 1, 2, 3, 2, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, -2, -5, -2],
        [-6, -4, -2, 0, 1, 2, 2, 1, 0, -2],
        [-12, -12, -10, -4, 2, 3, 2, -5, -12, -12],
    ];

    internal static string QMonocleSoundSync(
        string lMonocleStage, IReadOnlyList<string> lMonocleValues, Func<string, string> lMonoclePhrase,
        QMonocleAudioState lMonocleState, Action<(string Slot, string Label, double Minimum, double Maximum,
            string Unit, bool Discrete, double Stride, int Index)[]> lMonocleFieldAction,
        out string lMonocleOptionField)
    {
        lMonocleOptionField = string.Empty;
        lMonocleState.QMonocleSkipPresence = lMonocleStage == "skip";
        lMonocleState.QMonocleModePresence = lMonocleStage == "normalize";
        lMonocleState.QMonocleProfilePresence =
            lMonocleStage is "normalize" or "equalizer" or "highpass" or "lowpass";
        lMonocleState.QMonocleEqualizerPresence = lMonocleStage == "equalizer";
        lMonocleState.QMonocleOptionPresence = lMonocleStage is "highpass" or "lowpass" or "noise";
        lMonocleState.QMonocleAlertPresence = false;
        lMonocleState.QMonocleFlagPresence = false;

        if (lMonocleStage == "volume")
        {
            lMonocleFieldAction([("gain", "Inspector.Volume.Gain", -24, 24, "dB", false, 1, 0)]);
            lMonocleState.QMonocleAlertPresence =
                QMonocleRule.QMonocleNumberRead(lMonocleValues.FirstOrDefault() ?? "", out double lMonocleNumber)
                && lMonocleNumber > 0;
            return string.Empty;
        }
        if (lMonocleStage is "highpass" or "lowpass")
        {
            lMonocleFieldAction(
            [
                ("frequency", "Inspector.Pass.Cutoff", lMonocleStage == "highpass" ? 20 : 3000,
                    lMonocleStage == "highpass" ? 300 : 20000, "Hz", false, 1, 0),
                ("stages", "Inspector.Pass.Steepness", 1, 8, "×12dB", true, 1, 1),
                ("resonance", "Inspector.Pass.Resonance", 0.1, 2, "Q", false, 1, 3),
            ]);
            var lMonocleProfiles = lMonocleStage == "highpass" ? QMonocleHighpassProfiles : QMonocleLowpassProfiles;
            QMonocleOptionsSync(lMonocleState.QMonocleProfileList,
                Array.ConvertAll(lMonocleProfiles, lMonocleItem => (lMonocleItem.Code, lMonocleItem.Caption)));
            lMonocleState.QMonocleProfileIndex = QMonocleProfileMatch(lMonocleStage, lMonocleValues);
            lMonocleState.QMonocleOptionCaption = lMonoclePhrase("Inspector.Pass.Poles");
            QMonocleOptionsSync(lMonocleState.QMonocleOptionList, [("1", "1 (6 dB)"), ("2", "2 (12 dB)")]);
            lMonocleState.QMonocleOptionIndex = QMonocleOptionFind(
                lMonocleState.QMonocleOptionList, lMonocleValues.ElementAtOrDefault(2));
            lMonocleOptionField = "poles";
            return string.Empty;
        }
        if (lMonocleStage == "noise")
        {
            lMonocleFieldAction(
            [
                ("reduction", "Processing.Step.NoiseReduction", 0, 30, "dB", false, 1, 0),
                ("floor", "Inspector.Noise.Floor", -80, -20, "dB", false, 1, 1),
                ("smoothness", "Inspector.Noise.Smoothing", 0, 50, "", true, 1, 4),
                ("adaptivity", "Inspector.Noise.Adaptivity", 0, 1, "", false, 1, 5),
                ("residual", "Inspector.Noise.Residual", -80, -20, "dB", false, 1, 6),
            ]);
            lMonocleState.QMonocleOptionCaption = lMonoclePhrase("Inspector.Noise.Noise");
            QMonocleOptionsSync(lMonocleState.QMonocleOptionList,
            [
                ("white", lMonoclePhrase("Inspector.Noise.White")),
                ("vinyl", lMonoclePhrase("Inspector.Noise.Vinyl")),
                ("shellac", lMonoclePhrase("Inspector.Noise.Shellac")),
            ]);
            lMonocleState.QMonocleOptionIndex = QMonocleOptionFind(
                lMonocleState.QMonocleOptionList, lMonocleValues.ElementAtOrDefault(3));
            lMonocleState.QMonocleFlagPresence = true;
            lMonocleState.QMonocleFlagCaption = lMonoclePhrase("Inspector.Noise.Track");
            lMonocleState.QMonocleFlagState = lMonocleValues.ElementAtOrDefault(2) == "1";
            lMonocleOptionField = "grain";
            return "track";
        }
        if (lMonocleStage == "normalize")
        {
            bool lMonocleDynamicFlag = lMonocleValues.FirstOrDefault() == "1";
            lMonocleState.QMonocleModeIndex = lMonocleDynamicFlag ? 1 : 0;
            string lMonocleKey = lMonocleDynamicFlag ? "Inspector.Dynamic." : "Inspector.Normalize.";
            string[] lMonocleChoices = lMonocleDynamicFlag
                ? new[] { "Gentle", "Leveler", "Voice", "Aggressive", "Music" }
                : new[] { "Loud", "Streaming", "Podcast", "Medium", "Dialogue",
                    "Audiobook", "Broadcast", "TV", "Film" };
            QMonocleOptionsSync(lMonocleState.QMonocleProfileList,
                Array.ConvertAll(lMonocleChoices, lMonocleChoice =>
                    (lMonocleChoice, lMonoclePhrase(lMonocleKey + lMonocleChoice))));
            lMonocleState.QMonocleProfileIndex = QMonocleProfileMatch(lMonocleStage, lMonocleValues);
            if (lMonocleDynamicFlag)
            {
                lMonocleFieldAction(
                [
                    ("frame", "Inspector.Dynamic.Frame", 50, 1000, "ms", true, 1, 5),
                    ("gauss", "Inspector.Dynamic.Smoothness", 3, 101, "", true, 2, 6),
                    ("gain", "Inspector.Dynamic.MaxGain", 1, 40, "", false, 1, 7),
                    ("compress", "Inspector.Dynamic.Compress", 0, 30, "", false, 1, 8),
                ]);
                return string.Empty;
            }
            lMonocleFieldAction(
            [
                ("target", "Inspector.Normalize.Target", -36, -5, "LUFS", false, 1, 2),
                ("peak", "Inspector.Normalize.Peak", -9, 0, "dBTP", false, 1, 3),
                ("range", "Inspector.Normalize.Range", 1, 20, "LU", false, 1, 4),
            ]);
            lMonocleState.QMonocleFlagPresence = true;
            lMonocleState.QMonocleFlagCaption = lMonoclePhrase("Inspector.Normalize.TwoPass");
            lMonocleState.QMonocleFlagState = lMonocleValues.ElementAtOrDefault(1) == "1";
            return "dual";
        }
        if (lMonocleStage == "equalizer")
        {
            lMonocleFieldAction([]);
            string[] lMonocleChoices = ["Flat", "BassBoost", "Bright", "Warm", "Loudness",
                "Vocal", "Deess", "Podcast", "Telephone"];
            QMonocleOptionsSync(lMonocleState.QMonocleProfileList,
                Array.ConvertAll(lMonocleChoices, lMonocleChoice =>
                    (lMonocleChoice, lMonoclePhrase("Inspector.Equalizer.Preset." + lMonocleChoice))));
            lMonocleState.QMonocleProfileIndex = QMonocleProfileMatch(lMonocleStage, lMonocleValues);
            return string.Empty;
        }
        lMonocleFieldAction([]);
        return string.Empty;
    }

    internal static void QMonocleOptionsSync(
        ObservableCollection<QMonocleOption> lMonocleTarget, (string Code, string Caption)[] lMonocleItems)
    {
        if (lMonocleTarget.Count == lMonocleItems.Length
            && lMonocleTarget.Zip(lMonocleItems).All(lMonoclePair =>
                lMonoclePair.First.QMonocleCode == lMonoclePair.Second.Code
                && lMonoclePair.First.QMonocleCaption == lMonoclePair.Second.Caption)) { return; }
        lMonocleTarget.Clear();
        foreach ((string lMonocleCode, string lMonocleCaption) in lMonocleItems)
            lMonocleTarget.Add(new QMonocleOption { QMonocleCode = lMonocleCode, QMonocleCaption = lMonocleCaption });
    }

    internal static string QMonocleTitleRead(string lMonocleStage) => lMonocleStage switch
    {
        "crop" => "Inspector.Step.Crop",
        "brightness" => "Inspector.Step.Brightness",
        "contrast" => "Inspector.Step.Contrast",
        "saturation" => "Inspector.Step.Saturation",
        "gamma" => "Inspector.Step.Gamma",
        "exposure" => "Inspector.Step.Exposure",
        "curve" => "Inspector.Step.Curve",
        "whitebalance" => "Inspector.Step.Whitebalance",
        "highpass" => "Inspector.Step.HighPass",
        "lowpass" => "Inspector.Step.LowPass",
        "noise" => "Inspector.Step.NoiseReduction",
        "equalizer" => "Inspector.Step.Equalizer",
        "volume" => "Processing.Step.Volume",
        "normalize" => "Inspector.Step.Normalize",
        "skip" => "Inspector.Step.NoProcessing",
        _ => "Inspector.Header.Title",
    };

    internal static (string, string)[] QMonocleProfileRead(string lMonocleStage, string lMonocleProfile)
    {
        var lMonocleProfiles = lMonocleStage == "highpass"
            ? QMonocleHighpassProfiles
            : lMonocleStage == "lowpass" ? QMonocleLowpassProfiles : [];
        foreach (var lMonocleItem in lMonocleProfiles)
        {
            if (lMonocleItem.Code != lMonocleProfile) { continue; }
            return
            [
                ("frequency", QMonocleValueFormat(lMonocleItem.Frequency)),
                ("stages", QMonocleValueFormat(lMonocleItem.Stages)),
                ("poles", QMonocleValueFormat(lMonocleItem.Poles)),
                ("resonance", QMonocleValueFormat(lMonocleItem.Resonance)),
            ];
        }
        return [];
    }

    internal static int QMonocleProfileMatch(string lMonocleStage, IReadOnlyList<string> lMonocleValues)
    {
        if (lMonocleStage is "highpass" or "lowpass")
        {
            if (QMonocleQuadRead(lMonocleValues, 0) is not (var lMonocleFrequency, var lMonocleStages,
                var lMonoclePoles, var lMonocleResonance)) { return -1; }
            var lMonocleProfiles = lMonocleStage == "highpass" ? QMonocleHighpassProfiles : QMonocleLowpassProfiles;
            return Array.FindIndex(lMonocleProfiles, lMonocleItem =>
                Math.Abs(lMonocleFrequency - lMonocleItem.Frequency) < 0.5
                && Math.Abs(lMonocleStages - lMonocleItem.Stages) < 0.05
                && Math.Abs(lMonoclePoles - lMonocleItem.Poles) < 0.05
                && Math.Abs(lMonocleResonance - lMonocleItem.Resonance) < 0.001);
        }
        if (lMonocleStage == "normalize")
        {
            if (lMonocleValues.FirstOrDefault() == "1")
            {
                return QMonocleQuadRead(lMonocleValues, 5) is (var lMonocleFrame, var lMonocleGauss,
                    var lMonocleGain, var lMonocleCompress)
                    ? Array.FindIndex(QMonocleDynamicProfiles, lMonocleItem =>
                        Math.Abs(lMonocleFrame - lMonocleItem.Item1) < 0.5
                        && Math.Abs(lMonocleGauss - lMonocleItem.Item2) < 0.5
                        && Math.Abs(lMonocleGain - lMonocleItem.Item3) < 0.05
                        && Math.Abs(lMonocleCompress - lMonocleItem.Item4) < 0.05)
                    : -1;
            }
            return QMonocleTripleRead(lMonocleValues, 2)
                is (var lMonocleTarget, var lMonoclePeak, var lMonocleRange)
                ? Array.FindIndex(QMonocleLoudnessProfiles, lMonocleItem =>
                    Math.Abs(lMonocleTarget - lMonocleItem.Item1) < 0.05
                    && Math.Abs(lMonoclePeak - lMonocleItem.Item2) < 0.05
                    && Math.Abs(lMonocleRange - lMonocleItem.Item3) < 0.05)
                : -1;
        }
        if (lMonocleStage == "equalizer" && lMonocleValues.Count == 20)
        {
            List<double> lMonocleGainList = new(10);
            int lMonocleBand = 0;
            foreach (double lMonocleTarget in QMonocleEqualizerGrid)
            {
                if (!QMonocleRule.QMonocleNumberRead(
                        lMonocleValues.ElementAtOrDefault(lMonocleBand * 2) ?? "", out double lMonocleFrequency)
                    || Math.Abs(lMonocleFrequency - lMonocleTarget) > 0.5
                    || !QMonocleRule.QMonocleNumberRead(
                        lMonocleValues.ElementAtOrDefault(lMonocleBand * 2 + 1) ?? "", out double lMonocleGain))
                    return -1;
                lMonocleGainList.Add(lMonocleGain);
                lMonocleBand++;
            }
            return Array.FindIndex(QMonocleEqualizerProfiles, lMonocleProfile =>
                lMonocleProfile.Zip(lMonocleGainList).All(lMonoclePair =>
                    Math.Abs(lMonoclePair.Second - lMonoclePair.First) <= 0.05));
        }
        return -1;
    }

    internal static string QMonocleValueFormat(double lMonocleValue) => QMonocleRule.QMonocleFormat(lMonocleValue, 3);

    private static (double, double, double)? QMonocleTripleRead(
        IReadOnlyList<string> lMonocleValues, int lMonocleOrigin) =>
        QMonocleRule.QMonocleNumberRead(
            lMonocleValues.ElementAtOrDefault(lMonocleOrigin) ?? "", out double lMonocleLead)
        && QMonocleRule.QMonocleNumberRead(
            lMonocleValues.ElementAtOrDefault(lMonocleOrigin + 1) ?? "", out double lMonocleSpan)
        && QMonocleRule.QMonocleNumberRead(
            lMonocleValues.ElementAtOrDefault(lMonocleOrigin + 2) ?? "", out double lMonocleTail)
            ? (lMonocleLead, lMonocleSpan, lMonocleTail) : null;

    private static (double, double, double, double)? QMonocleQuadRead(
        IReadOnlyList<string> lMonocleValues, int lMonocleOrigin) =>
        QMonocleTripleRead(lMonocleValues, lMonocleOrigin) is (var lMonocleLead, var lMonocleSpan, var lMonocleTail)
        && QMonocleRule.QMonocleNumberRead(
            lMonocleValues.ElementAtOrDefault(lMonocleOrigin + 3) ?? "", out double lMonoclePeak)
            ? (lMonocleLead, lMonocleSpan, lMonocleTail, lMonoclePeak) : null;

    private static int QMonocleOptionFind(ObservableCollection<QMonocleOption> lMonocleList, string? lMonocleCode)
    {
        int lMonocleIndex = 0;
        foreach (QMonocleOption lMonocleItem in lMonocleList)
        {
            if (lMonocleItem.QMonocleCode == lMonocleCode) { return lMonocleIndex; }
            lMonocleIndex++;
        }
        return -1;
    }
}
