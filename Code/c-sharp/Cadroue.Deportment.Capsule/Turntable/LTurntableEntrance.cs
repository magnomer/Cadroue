using System.Globalization;
using System.Runtime.InteropServices;

namespace Cadroue.Capsule;

public sealed class LTurntableEntrance
{
    private const int LTurntableStyleIndex = -20;
    private const nint LTurntableStyleFlag = 0x08000000;
    private readonly LSpindleEntrance _lTurntableSystem;
    private readonly LPlatterEntrance _lTurntableFlyleaf;
    private readonly object _lTurntableGate = new();
    private readonly object _lTurntableFilterGate = new();
    private readonly Dictionary<LTurntableSlot, LTurntableEngine> _lTurntableSlots = [];
    private readonly Dictionary<LTurntableSlot, string> _lTurntablePictures = [];
    private readonly Dictionary<LTurntableSlot, string> _lTurntableSounds = [];
    private LTurntableOptic _lTurntableOptic = new(
        false, false,
        LTurntableUse.LTurntableUseInactivity, string.Empty, new LTurntableTint(0, 0, 0, 0, 0));
    private LTurntableBypass _lTurntableBypass = LTurntableBypass.LTurntableBypassFiltration;
    private readonly Queue<(LTurntableSlot, LTurntableLevel?)> _lTurntableQueue = new();
    private LTurntableLevel? _lTurntableLevel;
    private string _lTurntableSource = string.Empty;
    private int? _lTurntableToken;
    private bool _lTurntableReadiness, _lTurntableClosure;
    private LTurntableEntrance(LSpindleEntrance lTurntableSystem, LPlatterEntrance lTurntableFlyleaf)
    {
        (_lTurntableSystem, _lTurntableFlyleaf) = (lTurntableSystem, lTurntableFlyleaf);
        _lTurntableSystem.LSpindleEntranceAdmission += LTurntableEntranceAccept;
        _lTurntableFlyleaf.LPlatterEntranceAdmission += LTurntableEntranceAccept;
        _lTurntableSystem.LSpindleEntranceAlteration += LTurntableEntranceHandle;
        _lTurntableSystem.LSpindleEntranceNotice += LTurntableEntranceRaise;
        _lTurntableFlyleaf.LPlatterEntranceAlteration += LTurntableEntranceHandle;
        _lTurntableFlyleaf.LPlatterEntranceNotice += LTurntableEntranceRaise;
    }
    public static LTurntableDriver LTurntableEntranceDriver { get; } = LPlatterEntrance.LPlatterPlatformDriver;
    public static LTurntableEntrance LTurntableEntranceCreate(
        LTurntableDriver? lTurntableDriver = null, string? lTurntableStageColor = null,
        string? lTurntableLensColor = null)
    {
        string lTurntableStage = string.IsNullOrWhiteSpace(lTurntableStageColor) ? "#FFFFFF" : lTurntableStageColor;
        string lTurntableLens = string.IsNullOrWhiteSpace(lTurntableLensColor) ? "#000000" : lTurntableLensColor;
        return new LTurntableEntrance(
            LSpindleEntrance.LSpindleEntranceCreate(lTurntableStage, lTurntableLens),
            LPlatterEntrance.LPlatterEntranceCreate(lTurntableDriver ?? LTurntableEntranceDriver));
    }
    public event Action<LTurntableAlteration>? LTurntableEntranceAlteration;
    public event Action? LTurntableEntranceReadiness;
    public event Action<LTurntableNotice>? LTurntableEntranceNotice;
    public LTurntableState LTurntableEntranceState
    {
        get
        {
            LTurntableEngine lTurntableDriver = _lTurntableFlyleaf.LPlatterEntranceReadiness
                ? LTurntableEngine.LTurntableFlyleafMode : LTurntableEngine.LTurntableSystemMode;
            lock (_lTurntableGate)
            {
                LTurntableEngine lTurntableMode = _lTurntableSlots.GetValueOrDefault(
                    LTurntableSlot.LTurntableSlotStage, lTurntableDriver);
                return new LTurntableState(lTurntableMode, _lTurntableSource, _lTurntableToken, _lTurntableReadiness,
                    lTurntableMode == LTurntableEngine.LTurntableSystemMode,
                    _lTurntableOptic.LTurntableOpticAudio.Length > 0, _lTurntableBypass);
            }
        }
    }
    public LTurntableCradle LTurntableEntranceBuild(LTurntableSlot lTurntableSlot, LTurntableEngine lTurntableDriver)
    {
        LTurntableCradle lTurntableCradle = lTurntableDriver switch
        {
            LTurntableEngine.LTurntableFlyleafMode => _lTurntableFlyleaf.LPlatterEntranceBuild(lTurntableSlot),
            LTurntableEngine.LTurntableSystemMode => _lTurntableSystem.LSpindleEntranceBuild(lTurntableSlot),
            _ => new LTurntableCradle(LTurntableVerdict.LTurntableRefusal, null),
        };
        if (lTurntableCradle.LTurntableCradleAnswer == LTurntableVerdict.LTurntableAttachment)
        {
            lock (_lTurntableFilterGate)
                lock (_lTurntableGate)
                {
                    LTurntableEntranceRecord(_lTurntableSlots, lTurntableSlot, lTurntableDriver);
                    _ = _lTurntablePictures.Remove(lTurntableSlot); _ = _lTurntableSounds.Remove(lTurntableSlot);
                }
            _ = LTurntableEntranceSync(lTurntableSlot, lTurntableDriver);
        }
        return lTurntableCradle;
    }
    public LTurntableVerdict LTurntableEntranceDispose(LTurntableSlot lTurntableSlot)
    {
        LTurntableVerdict lTurntableFlyleaf = _lTurntableFlyleaf.LPlatterEntranceDetach(lTurntableSlot);
        LTurntableVerdict lTurntableSystem = _lTurntableSystem.LSpindleEntranceDetach(lTurntableSlot);
        lock (_lTurntableFilterGate)
            lock (_lTurntableGate)
            {
                _ = _lTurntableSlots.Remove(lTurntableSlot);
                _ = _lTurntablePictures.Remove(lTurntableSlot); _ = _lTurntableSounds.Remove(lTurntableSlot);
            }
        if (lTurntableSlot == LTurntableSlot.LTurntableSlotStage) LTurntableStageClear();
        return lTurntableFlyleaf == LTurntableVerdict.LTurntableDetachment
            ? LTurntableVerdict.LTurntableDetachment : lTurntableSystem;
    }
    public LTurntableVerdict LTurntableEntrancePrepare(LTurntableSlot lTurntableSlot)
    {
        if (_lTurntableFlyleaf.LPlatterEntranceFind(lTurntableSlot) is not { } lTurntableScreen)
        { return LTurntableVerdict.LTurntableStasis; }
        bool lTurntableSurface = LTurntableEntranceSet(lTurntableScreen.LTurntableScreenSurface);
        bool lTurntableOverlay = LTurntableEntranceSet(lTurntableScreen.LTurntableScreenOverlay);
        return lTurntableSurface || lTurntableOverlay
            ? LTurntableVerdict.LTurntableAcceptance : LTurntableVerdict.LTurntableStasis;
    }
    public LTurntableVerdict LTurntableEntranceOpen(
        LTurntableSlot lTurntableSlot, LTurntableSource lTurntableSource, int lTurntableToken)
    {
        LTurntableVerdict lTurntableVerdict = lTurntableSource switch
        {
            LTurntableClip =>
                _lTurntableFlyleaf.LPlatterEntranceOpen(lTurntableSlot, lTurntableSource, lTurntableToken),
            LTurntableFile =>
                _lTurntableSystem.LSpindleEntranceOpen(lTurntableSlot, lTurntableSource, lTurntableToken),
            _ => LTurntableVerdict.LTurntableRefusal,
        };
        if (lTurntableVerdict == LTurntableVerdict.LTurntableAcceptance
            && lTurntableSlot == LTurntableSlot.LTurntableSlotStage)
            LTurntableEntranceReadiness?.Invoke();
        return lTurntableVerdict;
    }
    private void LTurntableEntranceAccept(LTurntableSlot lTurntableSlot, string lTurntablePath, int lTurntableToken)
    {
        if (lTurntableSlot != LTurntableSlot.LTurntableSlotStage) return;
        lock (_lTurntableGate)
            (_lTurntableSource, _lTurntableToken, _lTurntableReadiness) = (lTurntablePath, lTurntableToken, false);
    }
    private void LTurntableStageClear()
    {
        lock (_lTurntableGate)
            (_lTurntableSource, _lTurntableToken, _lTurntableReadiness) = (string.Empty, null, false);
        LTurntableEntranceReadiness?.Invoke();
    }
    public LTurntableVerdict LTurntableEntrancePlay(LTurntableSlot lTurntableSlot, LTurntableMotion lTurntableMotion) =>
        LTurntableEntranceResolve(lTurntableSlot) == LTurntableEngine.LTurntableFlyleafMode
            ? _lTurntableFlyleaf.LPlatterEntrancePlay(lTurntableSlot, lTurntableMotion)
            : _lTurntableSystem.LSpindleEntrancePlay(lTurntableSlot, lTurntableMotion);
    public LTurntableVerdict LTurntableEntranceSeek(
        LTurntableSlot lTurntableSlot, TimeSpan lTurntableCursor, LTurntablePosition lTurntablePosition) =>
        LTurntableEntranceResolve(lTurntableSlot) == LTurntableEngine.LTurntableFlyleafMode
            ? _lTurntableFlyleaf.LPlatterEntranceSeek(lTurntableSlot, lTurntableCursor)
            : _lTurntableSystem.LSpindleEntranceSeek(lTurntableSlot, lTurntableCursor, lTurntablePosition);
    public LTurntableVerdict LTurntableEntranceApply(
        LTurntableSlot lTurntableSlot, LTurntableSetting lTurntableSetting)
    {
        if (lTurntableSetting is LTurntableOptic lTurntableOptic) { return LTurntableEntranceApply(lTurntableOptic); }
        if (lTurntableSetting is not LTurntableLevel lTurntableLevel)
            return LTurntableEntranceDispatch(lTurntableSlot, lTurntableSetting);
        if (!double.IsFinite(lTurntableLevel.LTurntableLevelVolume)) { return LTurntableVerdict.LTurntableRefusal; }
        return LTurntableLevelApply(lTurntableSlot, lTurntableLevel);
    }
    private LTurntableVerdict LTurntableLevelApply(LTurntableSlot lTurntableSlot, LTurntableLevel? lTurntableLevel)
    {
        lock (_lTurntableGate)
        {
            if (_lTurntableClosure) return LTurntableVerdict.LTurntableClosure;
            _lTurntableQueue.Enqueue((lTurntableSlot, lTurntableLevel));
            if (_lTurntableQueue.Count > 1) return LTurntableVerdict.LTurntableDeferral;
        }
        LTurntableVerdict? lTurntableReply = null;
        System.Runtime.ExceptionServices.ExceptionDispatchInfo? lTurntableFailure = null;
        while (true)
        {
            bool lTurntableFlag = lTurntableReply.HasValue || lTurntableLevel is null;
            lTurntableLevel ??= _lTurntableLevel;
            try
            {
                LTurntableVerdict lTurntableCode = lTurntableLevel is null ? LTurntableVerdict.LTurntableStasis
                    : LTurntableEntranceDispatch(lTurntableSlot, lTurntableLevel);
                lTurntableReply ??= lTurntableCode;
                lock (_lTurntableGate)
                {
                    if (_lTurntableClosure) break;
                    if (lTurntableCode is LTurntableVerdict.LTurntableAcceptance or LTurntableVerdict.LTurntableStasis)
                        _lTurntableLevel = lTurntableLevel;
                }
                if (lTurntableFlag && lTurntableSlot == LTurntableSlot.LTurntableSlotStage && lTurntableLevel != null)
                    LTurntableLevelAlteration?.Invoke(lTurntableLevel, lTurntableCode);
            }
            catch (Exception lTurntableFault)
            {
                lTurntableFailure ??= System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(lTurntableFault);
                lTurntableReply ??= LTurntableVerdict.LTurntableRefusal;
            }
            lock (_lTurntableGate)
            {
                if (_lTurntableClosure || !_lTurntableQueue.TryDequeue(out _)) break;
                if (!_lTurntableQueue.TryPeek(out var lTurntableItem)) break;
                (lTurntableSlot, lTurntableLevel) = lTurntableItem;
            }
        }
        lTurntableFailure?.Throw();
        lock (_lTurntableGate)
            return _lTurntableClosure ? LTurntableVerdict.LTurntableClosure : lTurntableReply.Value;
    }
    public event Action<LTurntableLevel, LTurntableVerdict>? LTurntableLevelAlteration;
    public static (double, string) LTurntableVolumeRead(double lTurntableVolume, double lTurntableWidth) =>
        (lTurntableWidth * lTurntableVolume / 100d, lTurntableVolume.ToString("0", CultureInfo.CurrentCulture));
    private LTurntableVerdict LTurntableEntranceDispatch(
        LTurntableSlot lTurntableSlot, LTurntableSetting lTurntableSetting) =>
        LTurntableEntranceResolve(lTurntableSlot) == LTurntableEngine.LTurntableFlyleafMode
            ? _lTurntableFlyleaf.LPlatterEntranceApply(lTurntableSlot, lTurntableSetting)
            : _lTurntableSystem.LSpindleEntranceApply(lTurntableSlot, lTurntableSetting);
    public LTurntableVerdict LTurntableEntranceApply(LTurntableOptic lTurntableOptic)
    {
        KeyValuePair<LTurntableSlot, LTurntableEngine>[] lTurntablePairs;
        lock (_lTurntableGate)
        {
            if (_lTurntableClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (lTurntableOptic == _lTurntableOptic && LTurntableFilterCheck(true))
                return LTurntableVerdict.LTurntableStasis;
            _lTurntableOptic = lTurntableOptic;
            lTurntablePairs = [.. _lTurntableSlots];
        }
        return LTurntableEntranceRaise(lTurntablePairs, true);
    }
    public LTurntableVerdict LTurntableEntranceApply(LTurntableBypass lTurntableBypass)
    {
        KeyValuePair<LTurntableSlot, LTurntableEngine>[] lTurntablePairs;
        lock (_lTurntableGate)
        {
            if (_lTurntableClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (lTurntableBypass == _lTurntableBypass && LTurntableFilterCheck(false))
                return LTurntableVerdict.LTurntableStasis;
            _lTurntableBypass = lTurntableBypass;
            lTurntablePairs = [.. _lTurntableSlots];
        }
        return LTurntableEntranceRaise(lTurntablePairs, false);
    }
    private LTurntableVerdict LTurntableEntranceRaise(
        KeyValuePair<LTurntableSlot, LTurntableEngine>[] lTurntablePairs, bool lTurntableFlag)
    {
        LTurntableVerdict lTurntableVerdict = LTurntableVerdict.LTurntableAcceptance;
        foreach ((LTurntableSlot lTurntableSlot, LTurntableEngine lTurntableDriver) in lTurntablePairs)
        {
            if (!lTurntableFlag && lTurntableDriver != LTurntableEngine.LTurntableSystemMode) continue;
            if ((lTurntableFlag ? LTurntableEntranceSync(lTurntableSlot, lTurntableDriver)
                : LTurntableFilterApply(lTurntableSlot, false)) == LTurntableVerdict.LTurntableRefusal)
                lTurntableVerdict = LTurntableVerdict.LTurntableRefusal;
        }
        LTurntableResult lTurntableResult = lTurntableVerdict == LTurntableVerdict.LTurntableRefusal
            ? LTurntableResult.LTurntableResultFailure : LTurntableResult.LTurntableResultSuccess;
        LTurntableEntranceAlteration?.Invoke(new LTurntableAlteration(
            LTurntableSlot.LTurntableSlotStage, lTurntableResult, null, string.Empty));
        return lTurntableVerdict;
    }
    public LTurntableVerdict LTurntableEntranceRelease(LTurntableSlot lTurntableSlot)
    {
        LTurntableVerdict lTurntableFlyleaf = _lTurntableFlyleaf.LPlatterEntranceRelease(lTurntableSlot);
        LTurntableVerdict lTurntableSystem = _lTurntableSystem.LSpindleEntranceRelease(lTurntableSlot);
        lock (_lTurntableFilterGate)
            lock (_lTurntableGate)
            { _ = _lTurntablePictures.Remove(lTurntableSlot); _ = _lTurntableSounds.Remove(lTurntableSlot); }
        if (lTurntableSlot == LTurntableSlot.LTurntableSlotStage) LTurntableStageClear();
        return lTurntableFlyleaf == LTurntableVerdict.LTurntableAcceptance
            ? LTurntableVerdict.LTurntableAcceptance : lTurntableSystem;
    }
    public LTurntableReading? LTurntableEntranceRead(LTurntableSlot lTurntableSlot) =>
        LTurntableEntranceResolve(lTurntableSlot) == LTurntableEngine.LTurntableFlyleafMode
            ? _lTurntableFlyleaf.LPlatterEntranceRead(lTurntableSlot)
            : _lTurntableSystem.LSpindleEntranceRead(lTurntableSlot);
    public LTurntableSpark LTurntableEntranceStart(
        string lTurntableAssembly, string lTurntableFallback,
        string lTurntableLibrary, LTurntableTrace lTurntableDetail) =>
        _lTurntableFlyleaf.LPlatterEntranceStart(
            lTurntableAssembly, lTurntableFallback, lTurntableLibrary, lTurntableDetail);
    public LTurntableVerdict LTurntableEntranceClose()
    {
        lock (_lTurntableFilterGate)
            lock (_lTurntableGate)
            {
                _lTurntableClosure = true;
                _lTurntableQueue.Clear();
                _lTurntableSlots.Clear(); _lTurntablePictures.Clear(); _lTurntableSounds.Clear();
                (_lTurntableSource, _lTurntableToken, _lTurntableReadiness) = (string.Empty, null, false);
            }
        _ = _lTurntableFlyleaf.LPlatterEntranceClose();
        return _lTurntableSystem.LSpindleEntranceClose();
    }

    private LTurntableEngine LTurntableEntranceResolve(LTurntableSlot lTurntableSlot)
    {
        lock (_lTurntableGate)
            if (_lTurntableSlots.TryGetValue(lTurntableSlot, out LTurntableEngine lTurntableDriver))
                return lTurntableDriver;
        return _lTurntableFlyleaf.LPlatterEntranceCheck(lTurntableSlot)
            ? LTurntableEngine.LTurntableFlyleafMode : LTurntableEngine.LTurntableSystemMode;
    }
    private LTurntableVerdict LTurntableEntranceSync(LTurntableSlot lTurntableSlot, LTurntableEngine lTurntableDriver)
    {
        LTurntableOptic lTurntableOptic;
        _ = LTurntableLevelApply(lTurntableSlot, null);
        lock (_lTurntableGate) { lTurntableOptic = _lTurntableOptic; }
        if (lTurntableDriver == LTurntableEngine.LTurntableFlyleafMode)
        {
            bool lTurntableActivity = lTurntableOptic.LTurntableOpticUse != LTurntableUse.LTurntableUseInactivity;
            LTurntableTint lTurntableTint = lTurntableOptic.LTurntableOpticTint;
            return _lTurntableFlyleaf.LPlatterEntranceApply(lTurntableSlot, new LTurntablePreview(
                lTurntableTint.LTurntableTintBrightness, lTurntableTint.LTurntableTintContrast,
                lTurntableTint.LTurntableTintSaturation, lTurntableTint.LTurntableTintHue,
                lTurntableActivity ? lTurntableTint.LTurntableTintRotation : 0,
                lTurntableActivity && lTurntableOptic.LTurntableOpticMirror,
                lTurntableActivity && lTurntableOptic.LTurntableOpticInversion));
        }
        LTurntableVerdict lTurntablePicture = LTurntableFilterApply(lTurntableSlot, true);
        LTurntableVerdict lTurntableSound = LTurntableFilterApply(lTurntableSlot, false);
        return lTurntablePicture == LTurntableVerdict.LTurntableRefusal
            || lTurntableSound == LTurntableVerdict.LTurntableRefusal
            ? LTurntableVerdict.LTurntableRefusal : LTurntableVerdict.LTurntableAcceptance;
    }
    private bool LTurntableFilterCheck(bool lTurntablePicture) =>
        _lTurntableSlots.All(lTurntablePair => lTurntablePair.Value != LTurntableEngine.LTurntableSystemMode
            || (_lTurntableSounds.ContainsKey(lTurntablePair.Key)
                && (!lTurntablePicture || _lTurntablePictures.ContainsKey(lTurntablePair.Key))));
    private string LTurntablePictureRead() =>
        _lTurntableOptic.LTurntableOpticUse == LTurntableUse.LTurntableUseInactivity
            || string.IsNullOrEmpty(_lTurntableOptic.LTurntableOpticColor)
            ? string.Empty
            : string.Format(CultureInfo.InvariantCulture, "lavfi=[{0}]", _lTurntableOptic.LTurntableOpticColor);
    private LTurntableVerdict LTurntableFilterApply(LTurntableSlot lTurntableSlot, bool lTurntablePicture)
    {
        var lTurntableTable = lTurntablePicture ? _lTurntablePictures : _lTurntableSounds;
        lock (_lTurntableFilterGate)
        {
            string lTurntableChain;
            lock (_lTurntableGate)
            {
                lTurntableChain = lTurntablePicture ? LTurntablePictureRead()
                    : _lTurntableBypass == LTurntableBypass.LTurntableBypassSource
                        ? string.Empty : _lTurntableOptic.LTurntableOpticAudio;
                if (lTurntableChain == lTurntableTable.GetValueOrDefault(lTurntableSlot))
                    return LTurntableVerdict.LTurntableAcceptance;
                _ = lTurntableTable.Remove(lTurntableSlot);
            }
            LTurntableVerdict lTurntableVerdict = _lTurntableSystem.LSpindleEntranceApply(lTurntableSlot,
                lTurntablePicture ? new LTurntableEffect(lTurntableChain) : new LTurntableSound(lTurntableChain));
            if (lTurntableVerdict == LTurntableVerdict.LTurntableAcceptance)
            {
                lock (_lTurntableGate) LTurntableEntranceRecord(lTurntableTable, lTurntableSlot, lTurntableChain);
            }
            else if (lTurntablePicture && lTurntableVerdict == LTurntableVerdict.LTurntableRefusal)
                _ = _lTurntableSystem.LSpindleEntranceApply(lTurntableSlot, new LTurntableEffect(string.Empty));
            return lTurntableVerdict;
        }
    }
    private void LTurntableEntranceHandle(LTurntableAlteration lTurntableAlteration)
    {
        LTurntableSlot lTurntableSlot = lTurntableAlteration.LTurntableAlterationSlot;
        LTurntableEngine? lTurntableDriver = null;
        bool lTurntableSuccess = lTurntableAlteration.LTurntableAlterationResult
            == LTurntableResult.LTurntableResultSuccess;
        bool lTurntableStage = lTurntableSlot == LTurntableSlot.LTurntableSlotStage;
        lock (_lTurntableFilterGate)
            lock (_lTurntableGate)
            {
                if (_lTurntableClosure) return;
                if (lTurntableStage && lTurntableAlteration.LTurntableAlterationToken != _lTurntableToken)
                    lTurntableSuccess = false;
                else if (lTurntableStage) _lTurntableReadiness = lTurntableSuccess;
                if (lTurntableSuccess
                    && _lTurntableSlots.TryGetValue(lTurntableSlot, out LTurntableEngine lTurntableMode))
                {
                    _ = _lTurntablePictures.Remove(lTurntableSlot); _ = _lTurntableSounds.Remove(lTurntableSlot);
                    lTurntableDriver = lTurntableMode;
                }
            }
        if (lTurntableDriver is { } lTurntableTarget) _ = LTurntableEntranceSync(lTurntableSlot, lTurntableTarget);
        if (lTurntableStage) LTurntableEntranceReadiness?.Invoke();
        LTurntableEntranceAlteration?.Invoke(lTurntableAlteration);
    }
    private void LTurntableEntranceRaise(LTurntableNotice lTurntableNotice) =>
        LTurntableEntranceNotice?.Invoke(lTurntableNotice);
    private static bool LTurntableEntranceSet(nint lWindow)
    {
        if (lWindow == IntPtr.Zero) { return false; }
        nint lTurntableStyle = LTurntableEntranceRead(lWindow, LTurntableStyleIndex);
        if (lTurntableStyle == IntPtr.Zero) { return false; }
        _ = LTurntableEntranceWrite(lWindow, LTurntableStyleIndex, lTurntableStyle | LTurntableStyleFlag);
        return true;
    }
    private static void LTurntableEntranceRecord<Item>(
        Dictionary<LTurntableSlot, Item> lTurntableTable, LTurntableSlot lTurntableSlot, Item lTurntableItem)
    { _ = lTurntableTable.Remove(lTurntableSlot); lTurntableTable.Add(lTurntableSlot, lTurntableItem); }
    [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")]
    private static extern nint LTurntableEntranceRead(nint lWindow, int lIndex);
    [DllImport("user32.dll", EntryPoint = "SetWindowLongPtrW")]
    private static extern nint LTurntableEntranceWrite(nint lWindow, int lIndex, nint lValue);
}
