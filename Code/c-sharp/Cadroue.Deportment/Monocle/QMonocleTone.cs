using System.ComponentModel;
using System.Globalization;
using Cadroue.Reception;

namespace Cadroue.Deportment;

internal sealed class QMonocleTone(Func<string, string> lMonoclePhrase)
{
    private readonly QMonocleToneState _qMonocleState = new();
    private QMonocleEntrance? _qMonocleEntrance;
    private bool _qMonocleWriting, _qMonocleOpenFlag;

    internal QMonocleToneState QMonocleState => _qMonocleState;

    internal void QMonocleToneOpen(QMonocleEntrance lMonocleEntrance)
    {
        if (_qMonocleOpenFlag) { return; }
        _qMonocleEntrance = lMonocleEntrance;
        _qMonocleOpenFlag = true;
        _qMonocleState.QMonocleSkipNotice = lMonoclePhrase("Inspector.Skip.Note");
        _qMonocleState.QMonocleResetCaption = lMonoclePhrase("Inspector.Video.GammaReset");
        _qMonocleState.QMonocleResetTip = lMonoclePhrase("Inspector.Video.GammaResetTooltip");
    }

    internal bool QMonocleToneShow(
        string lMonocleStage, LRegimenView lMonocleView, bool lMonoclePreviewFlag, bool lMonocleFlyleafFlag,
        out string? lMonocleMessage)
    {
        lMonocleMessage = null;
        string? lMonocleKey = lMonocleStage switch
        {
            "skip" => "skip",
            "brightness" or "contrast" or "saturation" => "tone",
            "exposure" => "exposure",
            "gamma" => "gamma",
            _ => null,
        };
        if (lMonocleKey is null) { return false; }

        LRegimenColorView lMonocleColor = lMonocleView.LRegimenColor;
        LRegimenGammaView lMonocleGamma = lMonocleColor.LRegimenColorGamma;
        LRegimenCapabilityView lMonocleCapability = lMonocleView.LRegimenCapability;
        (uint lMonocleSection, bool lMonocleAccess) = lMonocleStage switch
        {
            "skip" => (1u, true),
            "exposure" => (3u, lMonocleCapability.LRegimenExposureCapability),
            "brightness" => (4u, lMonocleCapability.LRegimenBrightnessCapability),
            "contrast" => (5u, lMonocleCapability.LRegimenContrastCapability),
            "gamma" => (6u, lMonocleCapability.LRegimenGammaCapability),
            _ => (7u, lMonocleCapability.LRegimenSaturationCapability),
        };
        if (lMonocleKey != "skip")
            lMonocleMessage = QMonocleRule.QMonocleNoticeRead(lMonocleView, lMonocleAccess, lMonocleKey);
        lMonocleAccess &= lMonocleView.LRegimenPresence && !lMonocleView.LRegimenAccessGuard;
        _qMonocleWriting = true;
        try
        {
            LRegimenRetentionView lMonocleRetention = lMonocleView.LRegimenRetention;
            (bool lMonocleActivity, bool lMonocleHolding) = lMonocleSection switch
            {
                1 => (lMonocleView.LRegimenOmission, lMonocleRetention.LRegimenSkipRetention),
                3 => (lMonocleColor.LRegimenExposureActivity, lMonocleRetention.LRegimenExposureRetention),
                4 => (lMonocleColor.LRegimenBrightnessActivity, lMonocleRetention.LRegimenBrightnessRetention),
                5 => (lMonocleColor.LRegimenContrastActivity, lMonocleRetention.LRegimenContrastRetention),
                6 => (lMonocleGamma.LRegimenGammaActivity, lMonocleRetention.LRegimenGammaRetention),
                _ => (lMonocleColor.LRegimenSaturationActivity, lMonocleRetention.LRegimenSaturationRetention),
            };
            bool lMonocleBaseAccess = !lMonocleView.LRegimenAccessGuard
                && (lMonocleSection < 2 || lMonocleView.LRegimenPresence);
            _qMonocleEntrance?.QMonocleHeaderSet("tone", lMonocleSection,
                lMonocleActivity, lMonocleBaseAccess && (lMonocleAccess || lMonocleActivity),
                lMonocleHolding, lMonocleBaseAccess && (lMonocleAccess || lMonocleHolding),
                lMonocleKey == "skip" ? lMonoclePhrase("Processing.Skip.Label") : null);
            _qMonocleState.QMonocleSkipPresence = lMonocleKey == "skip";
            _qMonocleState.QMonocleResetPresence = lMonocleKey == "gamma";
            _qMonocleState.QMonocleResetAccess = lMonocleAccess;
            _qMonocleState.QMonocleFieldAccess = lMonocleAccess;
            string? lMonocleNoticeKey = !lMonocleAccess || lMonoclePreviewFlag ? null : lMonocleStage switch
            {
                "gamma" => "Inspector.Video.GammaPreviewMpv",
                "exposure" => "Inspector.Video.ExposurePreviewMpv",
                "contrast" when !lMonocleFlyleafFlag => "Inspector.Video.ContrastPreview",
                _ => null,
            };
            _qMonocleState.QMonocleNotice =
                lMonocleNoticeKey is null ? string.Empty : lMonoclePhrase(lMonocleNoticeKey);

            (string Code, string Label, double Value, double Minimum, double Maximum, double Origin)[] lMonocleSlots =
                lMonocleStage switch
                {
                    "exposure" => [("0", "Inspector.Common.Amount", lMonocleColor.LRegimenExposureValue, -3, 3, 0)],
                    "brightness" =>
                        [("1", "Inspector.Common.Amount", lMonocleColor.LRegimenBrightnessValue, -100, 100, 0)],
                    "contrast" => [("2", "Inspector.Common.Amount", lMonocleColor.LRegimenContrastValue, 0, 200, 100)],
                    "saturation" =>
                        [("3", "Inspector.Common.Amount", lMonocleColor.LRegimenSaturationValue, 0, 200, 100)],
                    "gamma" =>
                    [
                        ("4", "Inspector.Video.Midtone", lMonocleGamma.LRegimenGammaMaster, -100, 100, 0),
                        ("5", "Inspector.Video.RedGamma", lMonocleGamma.LRegimenGammaRed, -100, 100, 0),
                        ("6", "Inspector.Video.GreenGamma", lMonocleGamma.LRegimenGammaGreen, -100, 100, 0),
                        ("7", "Inspector.Video.BlueGamma", lMonocleGamma.LRegimenGammaBlue, -100, 100, 0),
                        ("8", "Inspector.Video.HighlightProtection", lMonocleGamma.LRegimenGammaHighlight, 0, 100, 0),
                    ],
                    _ => [],
                };
            string lMonocleUnit = lMonocleStage == "exposure" ? "EV" : "%";
            double lMonocleIncrement = lMonocleStage == "exposure" ? 0.01 : 1;
            QMonocleFieldsSync(lMonocleSlots, lMonocleUnit, lMonocleIncrement);
            return true;
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleFieldReset(string? lMonocleSlot)
    {
        if (_qMonocleWriting || string.IsNullOrEmpty(lMonocleSlot)) { return; }
        foreach (QMonocleField lMonocleField in _qMonocleState.QMonocleFieldList)
        {
            if (lMonocleField.QMonocleSlot == lMonocleSlot)
            {
                _qMonocleEntrance?.QMonocleSlotSet(lMonocleSlot, lMonocleField.QMonocleOrigin);
                return;
            }
        }
    }

    internal void QMonocleToneHide()
    {
        _qMonocleWriting = true;
        try
        {
            QMonocleRule.QMonocleRowClear(_qMonocleState.QMonocleFieldList, QMonocleFieldHandle);
            _qMonocleState.QMonocleNotice = string.Empty;
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleToneClose()
    {
        if (!_qMonocleOpenFlag) { return; }
        _qMonocleOpenFlag = false;
        QMonocleToneHide();
    }

    private void QMonocleFieldsSync(
        (string Code, string Label, double Value, double Minimum, double Maximum, double Origin)[] lMonocleSlots,
        string lMonocleUnit, double lMonocleIncrement)
    {
        QMonocleRule.QMonocleRowSync(_qMonocleState.QMonocleFieldList, lMonocleSlots.Length, QMonocleFieldHandle);
        foreach ((QMonocleField lMonocleRow, var lMonocleSlot)
            in _qMonocleState.QMonocleFieldList.Zip(lMonocleSlots))
        {
            lMonocleRow.QMonocleSlot = lMonocleSlot.Code;
            lMonocleRow.QMonocleCaption = lMonoclePhrase(lMonocleSlot.Label);
            lMonocleRow.QMonocleUnit = lMonocleUnit;
            lMonocleRow.QMonocleMinimum = lMonocleSlot.Minimum;
            lMonocleRow.QMonocleMaximum = lMonocleSlot.Maximum;
            lMonocleRow.QMonocleIncrement = lMonocleIncrement;
            lMonocleRow.QMonocleOrigin = lMonocleSlot.Origin;
            lMonocleRow.QMonocleValue = lMonocleSlot.Value;
            lMonocleRow.QMonocleInput = lMonocleSlot.Value.ToString("0.##", CultureInfo.InvariantCulture);
        }
    }

    private void QMonocleFieldHandle(object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent) =>
        QMonocleRule.QMonocleFieldDispatch(
            _qMonocleWriting, lMonocleSender, lMonocleEvent,
            (lMonocleSlot, lMonocleValue) => _qMonocleEntrance?.QMonocleSlotSet(lMonocleSlot, lMonocleValue),
            (lMonocleSlot, lMonocleInput) => _qMonocleEntrance?.QMonocleSlotUpdate(lMonocleSlot, lMonocleInput));
}
