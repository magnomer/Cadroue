using System.ComponentModel;
using System.Globalization;

namespace Cadroue.Deportment;

internal sealed class QMonocleAudio(Func<string, string> lMonoclePhrase)
{
    private readonly QMonocleAudioState _qMonocleState = new();
    private QMonocleEntrance? _qMonocleEntrance;
    private string _qMonocleStage = string.Empty;
    private string _qMonocleOptionField = string.Empty;
    private string _qMonocleFlagField = string.Empty;
    private bool _qMonocleWriting, _qMonocleOpenFlag;

    internal QMonocleAudioState QMonocleState => _qMonocleState;

    internal void QMonocleAudioOpen(QMonocleEntrance lMonocleEntrance)
    {
        if (_qMonocleOpenFlag) { return; }
        _qMonocleEntrance = lMonocleEntrance;
        _qMonocleOpenFlag = true;
        _qMonocleWriting = true;
        try
        {
            _qMonocleState.QMonocleSkipNotice = lMonoclePhrase("Inspector.Skip.Note");
            _qMonocleState.QMonocleModeCaption = lMonoclePhrase("Inspector.Normalize.Mode");
            _qMonocleState.QMonocleProfileCaption = lMonoclePhrase("Terms.Preset");
            _qMonocleState.QMonocleAddCaption = lMonoclePhrase("Inspector.Equalizer.Add");
            _qMonocleState.QMonocleNotice = lMonoclePhrase("Inspector.Normalize.Notice");
            _qMonocleState.QMonocleAlertNotice = lMonoclePhrase("Inspector.Volume.ClipNotice");
            QMonocleSound.QMonocleOptionsSync(_qMonocleState.QMonocleModeList,
            [
                ("Loudness", lMonoclePhrase("Inspector.Normalize.Loudness")),
                ("Dynamic", lMonoclePhrase("Inspector.Normalize.Dynamic")),
            ]);
            _qMonocleState.PropertyChanged += QMonocleStateHandle;
        }
        finally { _qMonocleWriting = false; }
    }

    internal bool QMonocleAudioShow(
        string lMonocleStage, bool lMonocleActivity, bool lMonoclePersistence,
        bool lMonocleSeal, IReadOnlyList<string> lMonocleValues)
    {
        if (lMonocleStage is not ("highpass" or "lowpass" or "noise" or "equalizer" or "volume"
            or "normalize" or "skip"))
            return false;

        _qMonocleWriting = true;
        try
        {
            _qMonocleStage = lMonocleStage;
            bool lMonocleAccess = !lMonocleSeal;
            _qMonocleEntrance?.QMonocleHeaderSet("audio", 0u,
                lMonocleActivity, lMonocleAccess, lMonoclePersistence, lMonocleAccess,
                lMonocleStage == "skip" ? lMonoclePhrase("Processing.Skip.Label") : null);
            _qMonocleState.QMonocleStackAccess = lMonocleAccess && lMonocleActivity;
            _qMonocleFlagField = QMonocleSound.QMonocleSoundSync(
                lMonocleStage, lMonocleValues, lMonoclePhrase, _qMonocleState,
                lMonocleSpecs => QMonocleFieldsSync(lMonocleSpecs, lMonocleValues),
                out _qMonocleOptionField);
            if (lMonocleStage == "equalizer")
                QMonocleBandsSync(lMonocleValues);
            else
                QMonocleRule.QMonocleRowClear(_qMonocleState.QMonocleBandList, QMonocleBandHandle);
            return true;
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleFlagToggle()
    {
        if (_qMonocleFlagField.Length == 0) { return; }
        QMonocleRule.QMonocleToggleRun(
            ref _qMonocleWriting,
            () => _qMonocleState.QMonocleFlagState,
            lMonocleFlag => _qMonocleState.QMonocleFlagState = lMonocleFlag,
            lMonocleFlag => _qMonocleEntrance?.QMonocleAudioHandle(
                _qMonocleFlagField, lMonocleFlag ? "true" : "false"));
    }

    internal void QMonocleBandAdd()
    {
        if (!_qMonocleWriting && _qMonocleStage == "equalizer")
            _qMonocleEntrance?.QMonocleAudioHandle("add", string.Empty);
    }

    internal void QMonocleBandRemove(int lMonocleIndex)
    {
        if (!_qMonocleWriting && _qMonocleStage == "equalizer" && lMonocleIndex >= 0)
            _qMonocleEntrance?.QMonocleAudioHandle("remove", lMonocleIndex.ToString(CultureInfo.InvariantCulture));
    }

    internal void QMonocleAudioHide()
    {
        _qMonocleWriting = true;
        try
        {
            _qMonocleStage = string.Empty;
            _qMonocleOptionField = string.Empty;
            _qMonocleFlagField = string.Empty;
            QMonocleRule.QMonocleRowClear(_qMonocleState.QMonocleFieldList, QMonocleFieldHandle);
            QMonocleRule.QMonocleRowClear(_qMonocleState.QMonocleBandList, QMonocleBandHandle);
        }
        finally { _qMonocleWriting = false; }
    }

    internal void QMonocleAudioClose()
    {
        if (!_qMonocleOpenFlag) { return; }
        _qMonocleOpenFlag = false;
        _qMonocleState.PropertyChanged -= QMonocleStateHandle;
        QMonocleAudioHide();
        _qMonocleState.QMonocleModeList.Clear();
        _qMonocleState.QMonocleProfileList.Clear();
        _qMonocleState.QMonocleOptionList.Clear();
    }

    private void QMonocleFieldsSync(
        (string Slot, string Label, double Minimum, double Maximum, string Unit,
            bool Discrete, double Stride, int Index)[] lMonocleSpecs,
        IReadOnlyList<string> lMonocleValues)
    {
        QMonocleRule.QMonocleRowSync(_qMonocleState.QMonocleFieldList, lMonocleSpecs.Length, QMonocleFieldHandle);
        foreach ((QMonocleField lMonocleRow, var lMonocleSpec)
            in _qMonocleState.QMonocleFieldList.Zip(lMonocleSpecs))
        {
            string lMonocleEntry = lMonocleValues.ElementAtOrDefault(lMonocleSpec.Index) ?? string.Empty;
            lMonocleRow.QMonocleSlot = lMonocleSpec.Slot;
            lMonocleRow.QMonocleCaption = lMonoclePhrase(lMonocleSpec.Label);
            lMonocleRow.QMonocleUnit = lMonocleSpec.Unit;
            lMonocleRow.QMonocleMinimum = lMonocleSpec.Minimum;
            lMonocleRow.QMonocleMaximum = lMonocleSpec.Maximum;
            lMonocleRow.QMonocleDiscreteFlag = lMonocleSpec.Discrete;
            lMonocleRow.QMonocleStride = lMonocleSpec.Stride;
            lMonocleRow.QMonocleInput = lMonocleEntry;
            if (QMonocleRule.QMonocleNumberRead(lMonocleEntry, out double lMonocleNumber))
                lMonocleRow.QMonocleValue = lMonocleNumber;
        }
    }

    private void QMonocleBandsSync(IReadOnlyList<string> lMonocleValues)
    {
        int lMonocleCount = lMonocleValues.Count / 2;
        QMonocleRule.QMonocleRowSync(_qMonocleState.QMonocleBandList, lMonocleCount, QMonocleBandHandle);
        string lMonocleRemoveCaption = lMonoclePhrase("Inspector.Equalizer.Remove");
        int lMonocleIndex = 0;
        foreach (QMonocleBand lMonocleRow in _qMonocleState.QMonocleBandList)
        {
            int lMonocleOffset = lMonocleIndex * 2;
            string lMonocleGainEntry = lMonocleValues.ElementAtOrDefault(lMonocleOffset + 1) ?? string.Empty;
            lMonocleRow.QMonocleIndex = lMonocleIndex;
            lMonocleRow.QMonocleRemoveCaption = lMonocleRemoveCaption;
            lMonocleRow.QMonocleFrequency = lMonocleValues.ElementAtOrDefault(lMonocleOffset) ?? string.Empty;
            lMonocleRow.QMonocleGainInput = lMonocleGainEntry;
            if (QMonocleRule.QMonocleNumberRead(lMonocleGainEntry, out double lMonocleGain))
                lMonocleRow.QMonocleGain = lMonocleGain;
            lMonocleIndex++;
        }
    }

    private void QMonocleStateHandle(object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent)
    {
        if (_qMonocleWriting) { return; }
        if (lMonocleEvent.PropertyName == nameof(QMonocleAudioState.QMonocleModeIndex)
            && _qMonocleState.QMonocleModeList.ElementAtOrDefault(_qMonocleState.QMonocleModeIndex)
                is { } lMonocleMode)
            _qMonocleEntrance?.QMonocleAudioHandle("mode", lMonocleMode.QMonocleCode);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleAudioState.QMonocleProfileIndex)
            && _qMonocleState.QMonocleProfileList.ElementAtOrDefault(_qMonocleState.QMonocleProfileIndex)
                is { } lMonocleProfile)
            _qMonocleEntrance?.QMonocleAudioHandle("preset", lMonocleProfile.QMonocleCode);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleAudioState.QMonocleOptionIndex)
            && _qMonocleOptionField.Length > 0
            && _qMonocleState.QMonocleOptionList.ElementAtOrDefault(_qMonocleState.QMonocleOptionIndex)
                is { } lMonocleOption)
            _qMonocleEntrance?.QMonocleAudioHandle(_qMonocleOptionField, lMonocleOption.QMonocleCode);
    }

    private void QMonocleFieldHandle(object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent) =>
        QMonocleRule.QMonocleFieldDispatch(
            _qMonocleWriting, lMonocleSender, lMonocleEvent,
            (lMonocleSlot, lMonocleValue) =>
                _qMonocleEntrance?.QMonocleAudioHandle(lMonocleSlot, QMonocleSound.QMonocleValueFormat(lMonocleValue)),
            (lMonocleSlot, lMonocleInput) => _qMonocleEntrance?.QMonocleAudioHandle(lMonocleSlot, lMonocleInput));

    private void QMonocleBandHandle(object? lMonocleSender, PropertyChangedEventArgs lMonocleEvent)
    {
        if (_qMonocleWriting || lMonocleSender is not QMonocleBand lMonocleBand) { return; }
        string lMonocleNumber = lMonocleBand.QMonocleIndex.ToString(CultureInfo.InvariantCulture);
        if (lMonocleEvent.PropertyName == nameof(QMonocleBand.QMonocleFrequency))
            _qMonocleEntrance?.QMonocleAudioHandle("freq:" + lMonocleNumber, lMonocleBand.QMonocleFrequency);
        else if (lMonocleEvent.PropertyName == nameof(QMonocleBand.QMonocleGain))
            _qMonocleEntrance?.QMonocleAudioHandle(
                "gain:" + lMonocleNumber, QMonocleSound.QMonocleValueFormat(lMonocleBand.QMonocleGain));
        else if (lMonocleEvent.PropertyName == nameof(QMonocleBand.QMonocleGainInput))
            _qMonocleEntrance?.QMonocleAudioHandle("gain:" + lMonocleNumber, lMonocleBand.QMonocleGainInput);
    }
}
