using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Globalization;
using Cadroue.Reception;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;

namespace Cadroue.Deportment;

internal static class QMonocleRule
{
    internal static Func<string, string> QMonoclePhraseBuild(Func<string, string>? lMonoclePhrase) =>
        lMonocleKey => lMonoclePhrase?.Invoke(lMonocleKey) ?? lMonocleKey;

    internal static string QMonocleFormat(double lMonocleValue, int lMonocleDecimals) =>
        lMonocleValue.ToString(
            lMonocleDecimals <= 0 ? "0" : "0." + new string('#', lMonocleDecimals),
            CultureInfo.InvariantCulture);

    internal static bool QMonocleNumberRead(string lMonocleValue, out double lMonocleNumber) =>
        double.TryParse(lMonocleValue, NumberStyles.Float, CultureInfo.InvariantCulture, out lMonocleNumber)
        && double.IsFinite(lMonocleNumber);

    internal static uint QMonocleFlagRead(string lMonocleFlag) => lMonocleFlag switch
    {
        "fixed" => 0,
        "lenient" => 1,
        "horizontal" => 2,
        "vertical" => 3,
        _ => uint.MaxValue,
    };

    internal static uint QMonocleInsetRead(string lMonocleSlot) => lMonocleSlot switch
    {
        "left" => 0,
        "top" => 1,
        "right" => 2,
        "bottom" => 3,
        _ => uint.MaxValue,
    };

    internal static uint QMonocleCodeRead(string lMonocleValue) =>
        uint.TryParse(lMonocleValue, NumberStyles.None, CultureInfo.InvariantCulture, out uint lMonocleCode)
        && lMonocleCode <= 8 ? lMonocleCode : uint.MaxValue;

    internal static (string, string)[] QMonocleFieldRead(
        string lMonocleStage, string lMonocleField, string lMonocleValue)
    {
        if (lMonocleField == "preset"
            && QMonocleSound.QMonocleProfileRead(lMonocleStage, lMonocleValue) is { Length: > 0 } lMonocleFields)
            return lMonocleFields;
        return [(lMonocleField, lMonocleValue)];
    }

    internal static string? QMonocleAudioRead(
        byte lMonocleResult, bool lMonocleRevision, bool lMonocleRemainder, Func<string, string> lMonoclePhrase)
    {
        if (lMonocleResult is 0 or 7) return null;
        if (lMonocleResult == 8)
        {
            string lMonocleMessage = lMonoclePhrase("Processing.Refusal.Propagation");
            return lMonocleRemainder
                ? lMonocleMessage + "\n" + lMonoclePhrase("Processing.Refusal.Preset") : lMonocleMessage;
        }
        if (lMonocleRevision) return lMonoclePhrase("Processing.Refusal.Preset");
        return lMonoclePhrase(lMonocleResult == 4 ? "Processing.Refusal.Save" : "Flow.Section.Refused");
    }

    internal static string? QMonocleMessageRead(
        LRegimenReply lMonocleReply, bool lMonoclePick, string lMonocleStage, Func<string, string> lMonoclePhrase)
    {
        var lMonocleVerdict = lMonocleReply.LRegimenVerdict;
        if (lMonocleVerdict is LRegimenVerdict.LRegimenRevision or LRegimenVerdict.LRegimenParity) return null;
        string lMonocleKey = lMonocleVerdict switch
        {
            LRegimenVerdict.LRegimenFailure => "Processing.Refusal.Save",
            LRegimenVerdict.LRegimenPropagation => "Processing.Refusal.Propagation",
            _ => QMonocleRefusalRead(lMonocleReply, lMonoclePick, lMonocleStage),
        };
        string lMonocleMessage = lMonoclePhrase(lMonocleKey);
        return string.IsNullOrWhiteSpace(lMonocleReply.LRegimenDetail)
            ? lMonocleMessage : lMonocleMessage + "\n" + lMonocleReply.LRegimenDetail;
    }

    private static string QMonocleRefusalRead(
        LRegimenReply lMonocleReply, bool lMonoclePick, string lMonocleStage) =>
        lMonoclePick && lMonocleReply.LRegimenVerdict == LRegimenVerdict.LRegimenRefusalInput
            ? "Inspector.Video.WhitebalanceInvalid"
            : lMonocleStage == "crop" ? "Inspector.Crop.RatioError" : "Inspector.Empty.Notice";

    internal static string? QMonocleNoticeRead(
        LRegimenView lMonocleView, bool lMonoclePermission, string lMonocleKey)
    {
        LRegimenCapabilityView lMonocleCapability = lMonocleView.LRegimenCapability;
        if (!lMonocleView.LRegimenPresence) return "Inspector.Video.NoSource";
        if (lMonocleView.LRegimenAccessGuard) return "Inspector.Video.Restricted";
        return lMonocleCapability.LRegimenVerification switch
        {
            LRegimenVerification.LRegimenVerificationProbe => "Inspector.Video.Checking",
            LRegimenVerification.LRegimenVerificationDenial =>
                lMonocleCapability.LRegimenDenial == LRegimenDenial.LRegimenDenialExhaustion
                    ? "Inspector.Video.CheckLimit" : "Inspector.Video.CheckDenied",
            LRegimenVerification.LRegimenVerificationFailure => "Inspector.Video.CheckFailed",
            LRegimenVerification.LRegimenVerificationSuccess => lMonoclePermission ? null : lMonocleKey switch
            {
                "curve" => "Inspector.Video.MissingCurve",
                "exposure" => "Inspector.Video.MissingExposure",
                "whitebalance" => "Inspector.Video.MissingBalance",
                _ => "Inspector.Video.MissingEq",
            },
            _ => "Inspector.Video.Unverified",
        };
    }

    internal static uint QMonocleSampleBuild(byte lMonocleRed, byte lMonocleGreen, byte lMonocleBlue) =>
        (uint)(lMonocleRed | lMonocleGreen << 8 | lMonocleBlue << 16);

    internal static void QMonocleToggleRun(
        ref bool lMonocleWriting, Func<bool> lMonocleReader, Action<bool> lMonocleWriter, Action<bool> lMonocleAction)
    {
        if (lMonocleWriting) { return; }
        bool lMonocleCurrent = lMonocleReader();
        lMonocleAction(!lMonocleCurrent);
        if (lMonocleReader() == lMonocleCurrent)
        {
            bool lMonocleGuard = lMonocleWriting;
            lMonocleWriting = true;
            try
            {
                lMonocleWriter(!lMonocleCurrent);
                lMonocleWriter(lMonocleCurrent);
            }
            finally { lMonocleWriting = lMonocleGuard; }
        }
    }

    internal static void QMonocleRowSync<Item>(
        ObservableCollection<Item> lMonocleList, int lMonocleCount,
        PropertyChangedEventHandler lMonocleHandler) where Item : ObservableObject, new()
    {
        while (lMonocleList.Count > lMonocleCount)
        {
            int lMonocleTail = lMonocleList.Count - 1;
            if (lMonocleList.ElementAtOrDefault(lMonocleTail) is { } lMonocleRow)
                lMonocleRow.PropertyChanged -= lMonocleHandler;
            lMonocleList.RemoveAt(lMonocleTail);
        }
        while (lMonocleList.Count < lMonocleCount)
        {
            Item lMonocleRow = new();
            lMonocleRow.PropertyChanged += lMonocleHandler;
            lMonocleList.Add(lMonocleRow);
        }
    }

    internal static void QMonocleRowClear<Item>(
        ObservableCollection<Item> lMonocleList,
        PropertyChangedEventHandler lMonocleHandler) where Item : ObservableObject
    {
        foreach (Item lMonocleRow in lMonocleList) { lMonocleRow.PropertyChanged -= lMonocleHandler; }
        lMonocleList.Clear();
    }

    internal static void QMonocleFieldDispatch(
        bool lMonocleWriting, object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent,
        Action<string, double> lMonocleValueAction, Action<string, string> lMonocleInputAction)
    {
        if (lMonocleWriting || lMonocleSender is not QMonocleField lMonocleField
            || lMonocleField.QMonocleSlot.Length == 0) { return; }
        if (lMonocleEvent.PropertyName == nameof(QMonocleField.QMonocleValue))
            lMonocleValueAction(lMonocleField.QMonocleSlot, lMonocleField.QMonocleValue);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleField.QMonocleInput))
            lMonocleInputAction(lMonocleField.QMonocleSlot, lMonocleField.QMonocleInput);
    }

    internal static IRelayCommand QMonocleActionRead(
        Dictionary<int, IRelayCommand> lMonocleMap, int lMonocleSlot, Action lMonocleAction)
    {
        if (lMonocleMap.TryGetValue(lMonocleSlot, out IRelayCommand? lMonocleCurrent)) { return lMonocleCurrent; }
        IRelayCommand lMonocleEntry = new RelayCommand(lMonocleAction);
        lMonocleMap.Add(lMonocleSlot, lMonocleEntry);
        return lMonocleEntry;
    }
}
