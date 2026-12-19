using System.ComponentModel;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QMonocleBalance(Func<string, string> lMonoclePhrase)
{
    private readonly QMonocleBalanceState _qMonocleState = new();
    private QMonocleEntrance? _qMonocleEntrance;
    private LRegimenView? _qMonocleView;
    private bool _qMonocleWriting, _qMonocleRecovery, _qMonocleOpenFlag, _qMonoclePreviewFlag, _qMonocleWhiteFlag;

    internal QMonocleBalanceState QMonocleState => _qMonocleState;

    internal void QMonocleBalanceOpen(QMonocleEntrance lMonocleEntrance)
    {
        if (_qMonocleOpenFlag) { return; }
        _qMonocleEntrance = lMonocleEntrance;
        _qMonocleOpenFlag = true;
        _qMonocleWriting = true;
        try
        {
            _qMonocleState.QMonocleMethodCaption = lMonoclePhrase("Inspector.Video.WhitebalanceMethod");
            _qMonocleState.QMonocleScaleCaption = lMonoclePhrase("Inspector.Video.WhitebalanceSaturation");
            _qMonocleState.QMonocleGreyCaption = lMonoclePhrase("Inspector.Video.WhitebalancePicker");
            _qMonocleState.QMonocleGreyTip = lMonoclePhrase("Inspector.Video.WhitebalancePickTooltip");
            _qMonocleState.QMonocleWhiteTip = lMonoclePhrase("Inspector.Video.WhitebalancePickWhiteTooltip");
            string[] lMonocleMethods = ["Average", "Minmax", "Median", "Manual"];
            QMonocleSound.QMonocleOptionsSync(_qMonocleState.QMonocleMethodList,
                lMonocleMethods.Select((lMonocleMethod, lMonocleIndex) =>
                    (lMonocleIndex.ToString(),
                        lMonoclePhrase("Inspector.Video.WhitebalanceMethod" + lMonocleMethod))).ToArray());
            _qMonocleState.PropertyChanged += QMonocleStateHandle;
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleBalanceShow(LRegimenView lMonocleView, bool lMonoclePreviewFlag)
    {
        _qMonocleWriting = true;
        try
        {
            (_qMonocleView, _qMonoclePreviewFlag) = (lMonocleView, lMonoclePreviewFlag);
            LRegimenBalanceView lMonocleBalance = lMonocleView.LRegimenBalance;
            _qMonocleState.QMonocleMethodIndex = lMonocleBalance.LRegimenBalanceMethod;
            _qMonocleState.QMonocleScaleValue = lMonocleBalance.LRegimenBalanceSaturation;
            _qMonocleState.QMonocleScaleInput =
                QMonocleRule.QMonocleFormat(lMonocleBalance.LRegimenBalanceSaturation, 2);
            QMonocleBalanceEnable(lMonocleView, lMonoclePreviewFlag);
            if (lMonocleBalance.LRegimenSamplePresence)
            {
                byte lMonocleRed = lMonocleBalance.LRegimenSampleRed;
                byte lMonocleGreen = lMonocleBalance.LRegimenSampleGreen;
                byte lMonocleBlue = lMonocleBalance.LRegimenSampleBlue;
                _qMonocleState.QMonocleSwatch = $"#{lMonocleRed:X2}{lMonocleGreen:X2}{lMonocleBlue:X2}";
                _qMonocleState.QMonocleSampleCaption = string.Format(
                    lMonoclePhrase("Inspector.Video.WhitebalanceSample"), lMonocleRed, lMonocleGreen, lMonocleBlue);
            }
            else
            {
                _qMonocleState.QMonocleSwatch = "#00000000";
                _qMonocleState.QMonocleSampleCaption = string.Empty;
            }
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonoclePickerSet(bool lMonocleWhiteFlag)
    {
        _qMonocleWhiteFlag = lMonocleWhiteFlag;
        if (_qMonocleView is { } lMonocleView) { QMonocleBalanceEnable(lMonocleView, _qMonoclePreviewFlag); }
    }

    internal void QMonocleFailureShow() =>
        _qMonocleState.QMonocleNotice = lMonoclePhrase("Inspector.Video.WhitebalanceDecode");

    internal void QMonocleBalanceReset()
    {
        if (_qMonocleWriting) { return; }
        if (_qMonocleRecovery)
            _qMonocleEntrance?.QMonocleSlotSet("balance", 100);
        else
            _qMonocleEntrance?.QMonocleChannelReset("balance");
    }

    internal void QMonocleBalanceClose()
    {
        if (!_qMonocleOpenFlag) { return; }
        _qMonocleOpenFlag = false;
        _qMonocleState.PropertyChanged -= QMonocleStateHandle;
        _qMonocleState.QMonocleMethodList.Clear();
    }

    private void QMonocleBalanceEnable(LRegimenView lMonocleView, bool lMonoclePreviewFlag)
    {
        var lMonocleCapability = lMonocleView.LRegimenCapability;
        var lMonocleBalance = lMonocleView.LRegimenBalance;
        bool lMonocleAccess = lMonocleView.LRegimenPresence && !lMonocleView.LRegimenAccessGuard;
        bool lMonocleManual = lMonocleBalance.LRegimenBalanceMethod == 3;
        bool lMonocleNeutralFlag = lMonocleBalance.LRegimenBalanceSaturation == 100;
        bool lMonocleAutomaticFlag = lMonocleCapability.LRegimenAutomaticCapability;
        bool lMonocleManualFlag = lMonocleCapability.LRegimenManualCapability
            && (lMonocleNeutralFlag || lMonocleCapability.LRegimenSaturationCapability);
        bool lMonoclePermission = lMonocleManual ? lMonocleManualFlag : lMonocleAutomaticFlag;

        bool lMonocleActivity = lMonocleBalance.LRegimenBalanceActivity;
        bool lMonocleRetention = lMonocleView.LRegimenRetention.LRegimenBalanceRetention;
        _qMonocleEntrance?.QMonocleHeaderSet("balance", 2u,
            lMonocleActivity, lMonocleAccess && (lMonoclePermission || lMonocleActivity),
            lMonocleRetention, lMonocleAccess && (lMonoclePermission || lMonocleRetention));

        foreach (QMonocleOption lMonocleItem in _qMonocleState.QMonocleMethodList)
            lMonocleItem.QMonocleAccess = lMonocleItem.QMonocleCode == "3" ? lMonocleManualFlag : lMonocleAutomaticFlag;
        _qMonocleState.QMonocleMethodAccess = lMonocleAccess && (lMonocleAutomaticFlag || lMonocleManualFlag);
        _qMonocleState.QMonocleWheelAccess = lMonocleAccess && lMonocleManualFlag;
        bool lMonocleSampleAccess = _qMonocleState.QMonocleWheelAccess
            && lMonocleView.LRegimenSourceVideo && lMonocleView.LRegimenPathPresence
            && lMonocleView.LRegimenSourceWidth > 0 && lMonocleView.LRegimenSourceHeight > 0;
        bool lMonoclePickAccess = lMonocleSampleAccess && lMonocleCapability.LRegimenSampleCapability;
        _qMonocleState.QMonocleGreyAccess = _qMonocleState.QMonocleWhiteAccess = lMonoclePickAccess;
        _qMonocleState.QMonocleScaleAccess = lMonocleAccess
            && lMonoclePermission && (!lMonocleManual || lMonocleCapability.LRegimenSaturationCapability);
        _qMonocleRecovery = !lMonocleManualFlag && !lMonoclePermission
            && lMonocleCapability.LRegimenManualCapability
            && (lMonocleManual || !lMonocleActivity);
        _qMonocleState.QMonocleResetAccess = lMonocleAccess && (lMonoclePermission || _qMonocleRecovery);
        _qMonocleState.QMonocleResetCaption = lMonoclePhrase(_qMonocleRecovery
            ? "Inspector.Video.NeutralSaturation" : "Inspector.Video.WhitebalanceReset");
        _qMonocleState.QMonocleResetTip = _qMonocleRecovery
            ? _qMonocleState.QMonocleResetCaption
            : lMonoclePhrase("Inspector.Video.WhitebalanceResetTooltip");

        string? lMonocleMessage = QMonocleRule.QMonocleNoticeRead(
            lMonocleView, lMonocleCapability.LRegimenBalanceCapability, "whitebalance");
        lMonocleMessage ??= _qMonocleRecovery ? "Inspector.Video.RestoreSaturation"
            : !lMonocleManualFlag && !lMonocleAutomaticFlag ? "Inspector.Video.DisableBalance"
            : !lMonocleCapability.LRegimenManualCapability ? "Inspector.Video.AutomaticOnly"
            : !lMonocleManualFlag ? "Inspector.Video.ManualNeutral"
            : !lMonocleAutomaticFlag && !lMonocleManual ? "Inspector.Video.ManualOnly"
            : lMonocleManual && !lMonocleCapability.LRegimenSaturationCapability ? "Inspector.Video.FixedSaturation"
            : !lMonocleManual ? "Inspector.Video.WhitebalanceWarning"
            : lMonoclePickAccess
                ? (_qMonocleWhiteFlag ? "Inspector.Video.WhitebalanceGuideWhite" : "Inspector.Video.WhitebalanceGuide")
                : "Inspector.Video.WheelGuide";
        string lMonocleNotice = lMonoclePhrase(lMonocleMessage);
        if (lMonocleSampleAccess && !lMonocleCapability.LRegimenSampleCapability)
            lMonocleNotice += "\n" + lMonoclePhrase("Inspector.Video.WhitebalanceSampleCrop");
        if (!lMonoclePreviewFlag && lMonocleAccess && lMonoclePermission)
            lMonocleNotice += "\n" + lMonoclePhrase("Inspector.Video.WhitebalancePreviewMpv");
        _qMonocleState.QMonocleNotice = lMonocleNotice;
    }

    private void QMonocleStateHandle(object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent)
    {
        if (_qMonocleWriting) { return; }
        if (lMonocleEvent.PropertyName == nameof(QMonocleBalanceState.QMonocleMethodIndex))
        {
            if (_qMonocleState.QMonocleMethodList.ElementAtOrDefault(_qMonocleState.QMonocleMethodIndex)
                is { } lMonocleItem)
                _qMonocleEntrance?.QMonocleBalanceSelect(lMonocleItem.QMonocleCode);
        }
        else if (lMonocleEvent.PropertyName == nameof(QMonocleBalanceState.QMonocleScaleValue))
            _qMonocleEntrance?.QMonocleSlotSet("balance", _qMonocleState.QMonocleScaleValue);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleBalanceState.QMonocleScaleInput))
            _qMonocleEntrance?.QMonocleSlotUpdate("balance", _qMonocleState.QMonocleScaleInput);
    }
}
