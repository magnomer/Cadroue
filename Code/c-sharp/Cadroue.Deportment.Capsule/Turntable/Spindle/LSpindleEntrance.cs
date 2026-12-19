using System.IO;
using System.Runtime.InteropServices;

namespace Cadroue.Capsule;

internal sealed class LSpindleEntrance
{
    private readonly LAccordEntrance _lSpindleAccord = new();
    private readonly string _lSpindleStageColor, _lSpindleLensColor;
    private readonly object _lSpindleGate = new();
    private readonly Dictionary<LTurntableSlot, LSpindleSlot> _lSpindleSlots = [];
    private readonly Dictionary<IntPtr, SynchronizationContext?> _lSpindleContext = [];
    private readonly Dictionary<IntPtr, int> _lSpindleCounts = [];
    private readonly HashSet<IntPtr> _lSpindleParks = [];
    private readonly Dictionary<IntPtr, Task> _lSpindleRests = [];
    private long _lSpindleSequence; private bool _lSpindleClosure;
    private LSpindleEntrance(string lSpindleStageColor, string lSpindleLensColor) =>
        (_lSpindleStageColor, _lSpindleLensColor) = (lSpindleStageColor, lSpindleLensColor);
    internal static LSpindleEntrance LSpindleEntranceCreate(string lSpindleStageColor, string lSpindleLensColor) =>
        new(lSpindleStageColor, lSpindleLensColor);
    internal event Action<LTurntableAlteration>? LSpindleEntranceAlteration;
    internal event Action<LTurntableSlot, string, int>? LSpindleEntranceAdmission;
    internal event Action<LTurntableNotice>? LSpindleEntranceNotice;
    internal LTurntableCradle LSpindleEntranceBuild(LTurntableSlot lSpindleSlot)
    {
        lock (_lSpindleGate)
        {
            if (_lSpindleClosure) { return new LTurntableCradle(LTurntableVerdict.LTurntableClosure, null); }
            LSpindleSlot lSpindleEntry = LSpindleKey.LSpindleKeyAdd(_lSpindleSlots, lSpindleSlot);
            if (lSpindleEntry.LSpindleSlotHost is not null) { return new(LTurntableVerdict.LTurntableRefusal, null); }
            return new(LTurntableVerdict.LTurntableAttachment,
                lSpindleEntry.LSpindleSlotHost = new(LSpindleEntranceCreate, LSpindleEntranceRemove));
        }
    }
    internal LTurntableVerdict LSpindleEntranceDetach(LTurntableSlot lSpindleSlot)
    {
        LSpindleHost? lSpindleHost;
        lock (_lSpindleGate)
        {
            if (_lSpindleClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (!_lSpindleSlots.TryGetValue(lSpindleSlot, out LSpindleSlot? lSpindleEntry)
                || lSpindleEntry.LSpindleSlotHost is null) { return LTurntableVerdict.LTurntableStasis; }
            (lSpindleHost, lSpindleEntry.LSpindleSlotHost) = (lSpindleEntry.LSpindleSlotHost, null);
            LSpindleEntranceClear(lSpindleEntry);
        }
        try { lSpindleHost.Dispose(); }
        catch (Exception lSpindleFault) { LSpindleEntranceRaise(lSpindleSlot, lSpindleFault.Message, true, 0); }
        return LTurntableVerdict.LTurntableDetachment;
    }
    internal LTurntableVerdict LSpindleEntranceOpen(
        LTurntableSlot lSpindleSlot, LTurntableSource lSpindleSource, int lSpindleToken)
    {
        if (lSpindleSource is not LTurntableFile lSpindleFile
            || string.IsNullOrWhiteSpace(lSpindleFile.LTurntableFilePath))
        { return LTurntableVerdict.LTurntableRefusal; }
        string lSpindlePath = LSpindleEntranceFind(lSpindleFile.LTurntableFileFolder);
        if (lSpindlePath.Length == 0)
        {
            LSpindleEntranceRaise(lSpindleSlot, "libmpv-2.dll was not found.", true, lSpindleToken);
            return LTurntableVerdict.LTurntableUnavailability;
        }
        lock (_lSpindleGate)
        {
            if (_lSpindleClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (!_lSpindleSlots.TryGetValue(lSpindleSlot, out LSpindleSlot? lSpindleEntry)
                || lSpindleEntry.LSpindleSlotHost is null) { return LTurntableVerdict.LTurntableRefusal; }
            IntPtr lWindow = lSpindleEntry.LSpindleSlotHost.Handle;
            if (lWindow == IntPtr.Zero || !_lSpindleContext.ContainsKey(lWindow))
            { return LTurntableVerdict.LTurntableRefusal; }
            long lSpindleGeneration = ++_lSpindleSequence;
            (lSpindleEntry.LSpindleSlotGeneration, lSpindleEntry.LSpindleSlotToken) =
                (lSpindleGeneration, lSpindleToken);
            Task<bool> lSpindleTail = lSpindleEntry.LSpindleSlotTail;
            LSpindleEntranceAdmission?.Invoke(lSpindleSlot, lSpindleFile.LTurntableFilePath, lSpindleToken);
            lSpindleEntry.LSpindleSlotTail = Task.Run(() => LSpindleEntranceLoad(lSpindleSlot, lWindow,
                lSpindleFile.LTurntableFilePath, lSpindlePath, lSpindleToken, lSpindleGeneration, lSpindleTail));
        }
        return LTurntableVerdict.LTurntableAcceptance;
    }
    internal LTurntableVerdict LSpindleEntrancePlay(LTurntableSlot lSpindleSlot, LTurntableMotion lSpindleMotion) =>
        LSpindleEntranceDispatch(lSpindleSlot, lSpindleTicket => _lSpindleAccord.LAccordEntranceSet(
            lSpindleTicket, "pause", lSpindleMotion == LTurntableMotion.LTurntableMotionPlayback ? "no" : "yes"));
    internal LTurntableVerdict LSpindleEntranceSeek(
        LTurntableSlot lSpindleSlot, TimeSpan lSpindleCursor, LTurntablePosition lSpindlePosition) =>
        LSpindleEntranceDispatch(lSpindleSlot, lSpindleTicket => _lSpindleAccord.LAccordEntranceDispatch(
            lSpindleTicket, LSpindleKey.LSpindleKeyBuild(lSpindleCursor, lSpindlePosition)));
    internal LTurntableVerdict LSpindleEntranceApply(LTurntableSlot lSpindleSlot, LTurntableSetting lSpindleSetting)
    {
        switch (lSpindleSetting)
        {
            case LTurntableLevel lSpindleLevel:
                return LSpindleEntranceDispatch(lSpindleSlot, lSpindleTicket => _lSpindleAccord.LAccordEntranceSet(
                    lSpindleTicket, "volume", LSpindleKey.LSpindleKeyFormat(lSpindleLevel.LTurntableLevelVolume)));
            case LTurntableEffect lSpindleEffect:
                LTurntableVerdict lSpindleVerdict = LSpindleEntranceDispatch(lSpindleSlot,
                    lSpindleTicket => _lSpindleAccord.LAccordEntranceSet(
                        lSpindleTicket, "vf", lSpindleEffect.LTurntableEffectChain));
                if (lSpindleVerdict == LTurntableVerdict.LTurntableAcceptance) { LSpindleEntranceUpdate(lSpindleSlot); }
                return lSpindleVerdict;
            case LTurntableSound lSpindleSound:
                return LSpindleEntranceDispatch(lSpindleSlot, lSpindleTicket => _lSpindleAccord.LAccordEntranceSet(
                    lSpindleTicket, "af", LSpindleKey.LSpindleKeyFormat(lSpindleSound.LTurntableSoundChain)));
            default: return LTurntableVerdict.LTurntableRefusal;
        }
    }
    internal LTurntableVerdict LSpindleEntranceRelease(LTurntableSlot lSpindleSlot)
    {
        lock (_lSpindleGate)
        {
            if (_lSpindleClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (!_lSpindleSlots.TryGetValue(lSpindleSlot, out LSpindleSlot? lSpindleEntry))
            { return LTurntableVerdict.LTurntableStasis; }
            if (lSpindleEntry.LSpindleSlotTicket != 0) { LSpindleEntranceClear(lSpindleEntry); }
            else if (!lSpindleEntry.LSpindleSlotTail.IsCompleted)
            { lSpindleEntry.LSpindleSlotGeneration = ++_lSpindleSequence; }
            else { return LTurntableVerdict.LTurntableStasis; }
            return LTurntableVerdict.LTurntableAcceptance;
        }
    }
    internal LTurntableReading LSpindleEntranceRead(LTurntableSlot lSpindleSlot)
    {
        long lSpindleTicket = LSpindleEntranceFind(lSpindleSlot);
        return lSpindleTicket == 0 ? new LTurntableReading(TimeSpan.Zero, false)
            : LSpindleKey.LSpindleKeyRead(_lSpindleAccord.LAccordEntranceRead(lSpindleTicket, "time-pos"),
                _lSpindleAccord.LAccordEntranceCheck(lSpindleTicket, "eof-reached"));
    }
    internal LTurntableVerdict LSpindleEntranceClose()
    {
        List<LSpindleHost> lSpindleHosts = [];
        lock (_lSpindleGate)
        {
            if (_lSpindleClosure) { return LTurntableVerdict.LTurntableClosure; }
            _lSpindleClosure = true;
            foreach (LSpindleSlot lSpindleEntry in _lSpindleSlots.Values)
            {
                LSpindleEntranceClear(lSpindleEntry);
                if (lSpindleEntry.LSpindleSlotHost is { } lSpindleHost)
                { lSpindleHosts.Add(lSpindleHost); lSpindleEntry.LSpindleSlotHost = null; }
            }
        }
        foreach (LSpindleHost lSpindleHost in lSpindleHosts)
        {
            try { lSpindleHost.Dispose(); }
            catch (Exception lSpindleFault)
            { LSpindleEntranceRaise(LTurntableSlot.LTurntableSlotStage, lSpindleFault.Message, true, 0); }
        }
        return LTurntableVerdict.LTurntableDetachment;
    }
    private async Task<bool> LSpindleEntranceLoad(
        LTurntableSlot lSpindleSlot, IntPtr lWindow, string lSpindleMediaPath, string lSpindleLibraryPath,
        int lSpindleToken, long lSpindleGeneration, Task<bool> lSpindleTail)
    {
        LTurntableResult lSpindleResult = LTurntableResult.LTurntableResultFailure;
        string lSpindleMessage = string.Empty;
        try
        {
            bool lSpindleCompletion = await lSpindleTail;
            long lSpindleTicket = await LSpindleEntrancePrepare(
                lSpindleSlot, lWindow, lSpindleLibraryPath, lSpindleToken, lSpindleGeneration, lSpindleCompletion);
            if (lSpindleTicket == 0)
            {
                lSpindleResult = LSpindleEntranceMatch(lSpindleSlot, lSpindleGeneration)
                    ? LTurntableResult.LTurntableResultFailure : LTurntableResult.LTurntableResultCancellation;
                return false;
            }
            (lSpindleResult, lSpindleMessage) = _lSpindleAccord.LAccordEntranceLoad(
                lSpindleTicket, lSpindleMediaPath, () => LSpindleEntranceMatch(lSpindleSlot, lSpindleGeneration));
        }
        catch (Exception lSpindleFault) { lSpindleMessage = lSpindleFault.GetBaseException().Message; }
        finally
        {
            try
            { LSpindleEntranceAlteration?.Invoke(new(lSpindleSlot, lSpindleResult, lSpindleToken, lSpindleMessage)); }
            catch (Exception) { }
        }
        return lSpindleResult == LTurntableResult.LTurntableResultSuccess;
    }
    private async Task<long> LSpindleEntrancePrepare(
        LTurntableSlot lSpindleSlot, IntPtr lWindow, string lSpindleLibraryPath,
        int lSpindleToken, long lSpindleGeneration, bool lSpindleCompletion)
    {
        Task? lSpindleRest;
        lock (_lSpindleGate)
        {
            if (!LSpindleEntranceCheck(lSpindleSlot, lSpindleGeneration)
                || !_lSpindleSlots.TryGetValue(lSpindleSlot, out LSpindleSlot? lSpindleEntry))
            { return 0; }
            if (lSpindleCompletion && lSpindleEntry.LSpindleSlotTicket != 0
                && lSpindleEntry.LSpindleSlotTarget == lWindow
                && string.Equals(
                    lSpindleEntry.LSpindleSlotLibrary, lSpindleLibraryPath, StringComparison.OrdinalIgnoreCase))
            { return lSpindleEntry.LSpindleSlotTicket; }
            LSpindleTicketClear(lSpindleEntry); lSpindleRest = _lSpindleRests.GetValueOrDefault(lWindow);
        }
        if (lSpindleRest is not null) { await lSpindleRest; }
        if (!LSpindleEntranceMatch(lSpindleSlot, lSpindleGeneration)) { return 0; }
        LAccordOpening lSpindleOpening = _lSpindleAccord.LAccordEntranceStart(lSpindleLibraryPath);
        if (!lSpindleOpening.LAccordOpeningPresence || lSpindleOpening.LAccordOpeningTicket == 0)
        {
            LSpindleEntranceRaise(
                lSpindleSlot, lSpindleOpening.LAccordOpeningMessage ?? "mpv_create failed.", true, lSpindleToken);
            return 0;
        }
        long lSpindleTicket = lSpindleOpening.LAccordOpeningTicket;
        lock (_lSpindleGate)
        { LSpindleKey.LSpindleKeyRecord(_lSpindleCounts, lWindow, _lSpindleCounts.GetValueOrDefault(lWindow) + 1); }
        string lSpindleColor = lSpindleSlot == LTurntableSlot.LTurntableSlotStage
            ? _lSpindleStageColor : _lSpindleLensColor;
        foreach ((string lSpindleName, string lSpindleValue) in LSpindleKey.LSpindleKeyBuild(
            lSpindleColor, lWindow, LSpindleEntranceResolve(lWindow)))
        {
            LAccordAnswer lSpindleAnswer =
                _lSpindleAccord.LAccordEntranceAdjust(lSpindleTicket, lSpindleName, lSpindleValue);
            if (!lSpindleAnswer.LAccordAnswerPresence || lSpindleAnswer.LAccordAnswerResult < 0)
            { LSpindleEntranceDispose(lSpindleTicket, lWindow); return 0; }
        }
        LAccordAnswer lSpindleInitialization = _lSpindleAccord.LAccordEntranceCommit(lSpindleTicket);
        if (!lSpindleInitialization.LAccordAnswerPresence || lSpindleInitialization.LAccordAnswerResult < 0)
        { LSpindleEntranceDispose(lSpindleTicket, lWindow); return 0; }
        lock (_lSpindleGate)
        {
            if (!LSpindleEntranceCheck(lSpindleSlot, lSpindleGeneration)
                || !_lSpindleSlots.TryGetValue(lSpindleSlot, out LSpindleSlot? lSpindleEntry))
            { LSpindleEntranceCancel(lSpindleTicket, lWindow); return 0; }
            (lSpindleEntry.LSpindleSlotTicket, lSpindleEntry.LSpindleSlotTarget, lSpindleEntry.LSpindleSlotLibrary) =
                (lSpindleTicket, lWindow, lSpindleLibraryPath);
            return lSpindleTicket;
        }
    }
    private LTurntableVerdict LSpindleEntranceDispatch(
        LTurntableSlot lSpindleSlot, Func<long, LAccordAnswer> lSpindleAction)
    {
        long lSpindleTicket = LSpindleEntranceFind(lSpindleSlot);
        if (lSpindleTicket == 0)
        { return _lSpindleClosure ? LTurntableVerdict.LTurntableClosure : LTurntableVerdict.LTurntableStasis; }
        LAccordAnswer lSpindleAnswer = lSpindleAction(lSpindleTicket);
        return lSpindleAnswer.LAccordAnswerPresence && lSpindleAnswer.LAccordAnswerResult >= 0
            ? LTurntableVerdict.LTurntableAcceptance : LTurntableVerdict.LTurntableRefusal;
    }
    private void LSpindleEntranceUpdate(LTurntableSlot lSpindleSlot)
    {
        long lSpindleTicket = LSpindleEntranceFind(lSpindleSlot);
        if (lSpindleTicket == 0) { return; }
        LAccordAnswer lSpindleState = _lSpindleAccord.LAccordEntranceCheck(lSpindleTicket, "pause");
        LAccordAnswer lSpindleTime = _lSpindleAccord.LAccordEntranceRead(lSpindleTicket, "time-pos");
        if (lSpindleState is { LAccordAnswerPresence: true, LAccordAnswerResult: >= 0, LAccordAnswerNumber: not 0 }
            && LSpindleKey.LSpindleKeyConvert(lSpindleTime) is TimeSpan lSpindleCursor)
        { _ = LSpindleEntranceSeek(lSpindleSlot, lSpindleCursor, LTurntablePosition.LTurntablePositionPrecision); }
    }
    private IntPtr LSpindleEntranceCreate(IntPtr lSpindleParent)
    {
        IntPtr lWindow = LSpindleEntranceBuild(0, "static", null, LSpindleKey.LSpindleChildStyle,
            0, 0, 0, 0, lSpindleParent, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero);
        if (lWindow == IntPtr.Zero) { return IntPtr.Zero; }
        lock (_lSpindleGate)
        { LSpindleKey.LSpindleKeyRecord(_lSpindleContext, lWindow, SynchronizationContext.Current); }
        return lWindow;
    }
    private void LSpindleEntranceRemove(IntPtr lWindow)
    {
        bool lSpindlePark;
        lock (_lSpindleGate)
        {
            foreach (LSpindleSlot lSpindleEntry in _lSpindleSlots.Values)
            { if (lSpindleEntry.LSpindleSlotTarget == lWindow) { LSpindleEntranceClear(lSpindleEntry); } }
            lSpindlePark = _lSpindleCounts.GetValueOrDefault(lWindow) > 0;
            if (lSpindlePark) { _ = _lSpindleParks.Add(lWindow); }
            else { _ = _lSpindleContext.Remove(lWindow); _ = _lSpindleRests.Remove(lWindow); }
        }
        _ = lSpindlePark ? LSpindleEntranceAttach(lWindow, LSpindleKey.LSpindleMessageParent) : 0;
        if (!lSpindlePark) { _ = LSpindleEntranceDispose(lWindow); }
    }
    private void LSpindleEntranceClear(LSpindleSlot lSpindleEntry)
    {
        lSpindleEntry.LSpindleSlotGeneration = ++_lSpindleSequence;
        LSpindleTicketClear(lSpindleEntry);
    }
    private void LSpindleTicketClear(LSpindleSlot lSpindleEntry)
    {
        (long lSpindleTicket, IntPtr lWindow) = (lSpindleEntry.LSpindleSlotTicket, lSpindleEntry.LSpindleSlotTarget);
        (lSpindleEntry.LSpindleSlotTicket, lSpindleEntry.LSpindleSlotTarget, lSpindleEntry.LSpindleSlotLibrary) =
            (0, IntPtr.Zero, string.Empty);
        if (lSpindleTicket != 0) { LSpindleEntranceCancel(lSpindleTicket, lWindow); }
    }
    private void LSpindleEntranceDispose(long lSpindleTicket, IntPtr lWindow)
    { lock (_lSpindleGate) { LSpindleEntranceCancel(lSpindleTicket, lWindow); } }
    private void LSpindleEntranceCancel(long lSpindleTicket, IntPtr lWindow)
    {
        if (_lSpindleAccord.LAccordEntranceRemove(lSpindleTicket) is not { } lSpindleAction) { return; }
        SynchronizationContext? lSpindleContext = _lSpindleContext.GetValueOrDefault(lWindow);
        Task lSpindleTail = _lSpindleRests.GetValueOrDefault(lWindow) ?? Task.CompletedTask;
        LSpindleKey.LSpindleKeyRecord(_lSpindleRests, lWindow, lSpindleTail.ContinueWith(_ =>
        {
            lSpindleAction();
            if (lSpindleContext is not null) { lSpindleContext.Post(_ => LSpindleEntranceFinish(lWindow), null); }
            else { LSpindleEntranceFinish(lWindow); }
        },
            CancellationToken.None, TaskContinuationOptions.LongRunning, TaskScheduler.Default));
    }
    private void LSpindleEntranceFinish(IntPtr lWindow)
    {
        bool lSpindleFlag;
        lock (_lSpindleGate)
        {
            int lSpindleCount = _lSpindleCounts.GetValueOrDefault(lWindow) - 1;
            if (lSpindleCount > 0) { LSpindleKey.LSpindleKeyRecord(_lSpindleCounts, lWindow, lSpindleCount); return; }
            _ = _lSpindleCounts.Remove(lWindow); lSpindleFlag = _lSpindleParks.Remove(lWindow);
            if (lSpindleFlag) { _ = _lSpindleContext.Remove(lWindow); _ = _lSpindleRests.Remove(lWindow); }
        }
        if (lSpindleFlag) { _ = LSpindleEntranceDispose(lWindow); }
    }
    private long LSpindleEntranceFind(LTurntableSlot lSpindleSlot)
    {
        lock (_lSpindleGate)
        { return _lSpindleClosure ? 0 : _lSpindleSlots.GetValueOrDefault(lSpindleSlot)?.LSpindleSlotTicket ?? 0; }
    }
    private bool LSpindleEntranceMatch(LTurntableSlot lSpindleSlot, long lSpindleGeneration)
    { lock (_lSpindleGate) { return LSpindleEntranceCheck(lSpindleSlot, lSpindleGeneration); } }
    private bool LSpindleEntranceCheck(LTurntableSlot lSpindleSlot, long lSpindleGeneration) =>
        !_lSpindleClosure && _lSpindleSlots.TryGetValue(lSpindleSlot, out LSpindleSlot? lSpindleEntry)
        && lSpindleEntry.LSpindleSlotGeneration == lSpindleGeneration;
    private void LSpindleEntranceRaise(
        LTurntableSlot lSpindleSlot, string lSpindleMessage, bool lSpindleFault, int lSpindleToken) =>
        LSpindleEntranceNotice?.Invoke(new(lSpindleMessage, lSpindleFault));
    private static string LSpindleEntranceFind(string lSpindleFolder)
    {
        foreach (string lSpindleRoot in LSpindleKey.LSpindleKeySplit(
            lSpindleFolder, AppContext.BaseDirectory, Environment.GetEnvironmentVariable("PATH"), Path.PathSeparator))
        {
            string lSpindleCandidate = Path.Join(lSpindleRoot, LSpindleKey.LSpindleLibraryFile);
            if (File.Exists(lSpindleCandidate)) { return lSpindleCandidate; }
        }
        return string.Empty;
    }
    private static string LSpindleEntranceResolve(IntPtr lWindow)
    {
        string lSpindleMonitor = LSpindleEntranceFind(lWindow);
        if (lSpindleMonitor.Length == 0) { return string.Empty; }
        byte[] lSpindleBuffer = new byte[LSpindleKey.LSpindleDeviceBytes];
        GCHandle lSpindlePin = GCHandle.Alloc(lSpindleBuffer, GCHandleType.Pinned);
        try
        {
            nint lSpindlePointer = lSpindlePin.AddrOfPinnedObject();
            for (int lSpindleIndex = 0; ; lSpindleIndex++)
            {
                Marshal.WriteInt32(lSpindlePointer, LSpindleKey.LSpindleDeviceBytes);
                if (!LSpindleEntranceScan(null, lSpindleIndex, lSpindlePointer, 0)) { return string.Empty; }
                string? lSpindleDevice = Marshal.PtrToStringUni(
                    Marshal.UnsafeAddrOfPinnedArrayElement(lSpindleBuffer, LSpindleKey.LSpindleDeviceOffset));
                if (!string.Equals(lSpindleDevice, lSpindleMonitor, StringComparison.OrdinalIgnoreCase)) { continue; }
                return Marshal.PtrToStringUni(Marshal.UnsafeAddrOfPinnedArrayElement(
                    lSpindleBuffer, LSpindleKey.LSpindleAdapterOffset)) ?? string.Empty;
            }
        }
        finally { lSpindlePin.Free(); }
    }
    private static string LSpindleEntranceFind(nint lWindow)
    {
        byte[] lSpindleBuffer = new byte[LSpindleKey.LSpindleMonitorBytes];
        GCHandle lSpindlePin = GCHandle.Alloc(lSpindleBuffer, GCHandleType.Pinned);
        try
        {
            nint lSpindlePointer = lSpindlePin.AddrOfPinnedObject();
            Marshal.WriteInt32(lSpindlePointer, LSpindleKey.LSpindleMonitorBytes);
            _ = LSpindleEntranceCheck(LSpindleEntranceRead(lWindow, LSpindleKey.LSpindleMonitorFlag), lSpindlePointer);
            return Marshal.PtrToStringUni(Marshal.UnsafeAddrOfPinnedArrayElement(
                lSpindleBuffer, LSpindleKey.LSpindleMonitorOffset)) ?? string.Empty;
        }
        finally { lSpindlePin.Free(); }
    }
    [DllImport("user32.dll", EntryPoint = "CreateWindowExW", CharSet = CharSet.Unicode)]
    private static extern IntPtr LSpindleEntranceBuild(int lExtended, string lClass, string? lTitle, int lStyle,
        int lLeft, int lTop, int lWidth, int lHeight, IntPtr lParent, IntPtr lMenu, IntPtr lInstance, IntPtr lData);
    [DllImport("user32.dll", EntryPoint = "DestroyWindow")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool LSpindleEntranceDispose(IntPtr lWindow);
    [DllImport("user32.dll", EntryPoint = "SetParent")]
    private static extern IntPtr LSpindleEntranceAttach(IntPtr lWindow, IntPtr lParent);
    [DllImport("user32.dll", EntryPoint = "MonitorFromWindow")]
    private static extern nint LSpindleEntranceRead(nint lWindow, int lFlags);
    [DllImport("user32.dll", EntryPoint = "GetMonitorInfoW")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool LSpindleEntranceCheck(nint lMonitor, nint lInfo);
    [DllImport("user32.dll", EntryPoint = "EnumDisplayDevicesW", CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool LSpindleEntranceScan(string? lDevice, int lIndex, nint lInfo, int lFlags);
}
