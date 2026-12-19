using System.IO;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.Loader;
using FlyleafLib;
using FlyleafLib.Controls.WPF;
using FlyleafLib.MediaFramework.MediaRenderer;
using FlyleafLib.MediaPlayer;
using static Cadroue.Capsule.LPlatterTable;

namespace Cadroue.Capsule;

internal sealed class LPlatterEntrance
{
    private readonly LTurntableDriver _lPlatterDriver;
    private readonly Dictionary<LTurntableSlot, LPlatterSlot> _lPlatterSlots = [];
    private readonly object _lPlatterGate = new();
    private string _lPlatterAssembly = string.Empty, _lPlatterFallback = string.Empty;
    private bool _lPlatterReadiness, _lPlatterClosure; private long _lPlatterSequence;
    private LPlatterEntrance(LTurntableDriver lPlatterDriver) => _lPlatterDriver = lPlatterDriver;
    internal static LTurntableDriver LPlatterPlatformDriver { get; } = new(LPlatterEntranceRun);
    internal bool LPlatterEntranceReadiness
    { get { lock (_lPlatterGate) { return !_lPlatterClosure && _lPlatterReadiness; } } }
    internal static LPlatterEntrance LPlatterEntranceCreate(LTurntableDriver lPlatterDriver) => new(lPlatterDriver);
    internal event Action<LTurntableAlteration>? LPlatterEntranceAlteration;
    internal event Action<LTurntableSlot, string, int>? LPlatterEntranceAdmission;
    internal event Action<LTurntableNotice>? LPlatterEntranceNotice;
    internal LTurntableSpark LPlatterEntranceStart(
        string lPlatterAssembly, string lPlatterFallback, string lPlatterLibrary, LTurntableTrace lPlatterDetail)
    {
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return LTurntableSpark.LTurntableSparkClosure; }
            if (_lPlatterReadiness) { return LTurntableSpark.LTurntableSparkReadiness; }
        }
        string lPlatterDefault = LPlatterEntranceFind(Path.Join(lPlatterFallback, LPlatterFallbackFolder));
        if (lPlatterDefault.Length == 0) { lPlatterDefault = LPlatterEntranceFind(lPlatterFallback); }
        string lPlatterTarget = LPlatterEntranceFind(lPlatterAssembly);
        if (lPlatterTarget.Length == 0) { lPlatterTarget = lPlatterDefault; }
        if (lPlatterTarget.Length == 0) { return LTurntableSpark.LTurntableSparkAbsence; }
        string lPlatterFolder = string.IsNullOrWhiteSpace(lPlatterLibrary) ? LPlatterEntranceSeek() : lPlatterLibrary;
        if (lPlatterFolder.Length == 0) { return LTurntableSpark.LTurntableSparkAbsence; }
        (string lPlatterLevel, string lPlatterJournal) = LPlatterTableFormat(lPlatterDetail, Environment.ProcessId);
        if (lPlatterJournal.Length > 0)
            lPlatterJournal = Path.Join(lPlatterFallback, LPlatterHomeFolder, lPlatterJournal);
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return LTurntableSpark.LTurntableSparkClosure; }
            (_lPlatterAssembly, _lPlatterFallback) = (lPlatterTarget, lPlatterDefault);
        }
        AssemblyLoadContext.Default.Resolving -= LPlatterEntranceResolve;
        AssemblyLoadContext.Default.Resolving += LPlatterEntranceResolve;
        try
        {
            bool lPlatterReadiness = _lPlatterDriver.LTurntableDriverAction(
                lPlatterTarget, lPlatterFolder, lPlatterLevel, lPlatterJournal);
            lock (_lPlatterGate)
            {
                if (_lPlatterClosure)
                {
                    AssemblyLoadContext.Default.Resolving -= LPlatterEntranceResolve;
                    return LTurntableSpark.LTurntableSparkClosure;
                }
                _lPlatterReadiness = lPlatterReadiness;
            }
            return lPlatterReadiness
                ? LTurntableSpark.LTurntableSparkReadiness : LTurntableSpark.LTurntableSparkFailure;
        }
        catch (Exception lPlatterFault) { return LPlatterTableSelect(lPlatterFault); }
    }
    internal LTurntableCradle LPlatterEntranceBuild(LTurntableSlot lPlatterSlot)
    {
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return new(LTurntableVerdict.LTurntableClosure, null); }
            if (!_lPlatterReadiness) { return new(LTurntableVerdict.LTurntableUnavailability, null); }
            LPlatterSlot lPlatterEntry = LPlatterEntranceAdd(lPlatterSlot);
            if (lPlatterEntry.LPlatterSlotHost is not null) { return new(LTurntableVerdict.LTurntableRefusal, null); }
            try
            {
                FlyleafHost lPlatterHost = new() { ToggleFullScreenOnDoubleClick = AvailableWindows.None };
                lPlatterHost.AttachedDragMove = AttachedDragMoveOptions.None;
                lPlatterEntry.LPlatterSlotContext = SynchronizationContext.Current;
                return new(LTurntableVerdict.LTurntableAttachment, lPlatterEntry.LPlatterSlotHost = lPlatterHost);
            }
            catch (Exception lPlatterFault)
            {
                LPlatterEntranceRaise(lPlatterSlot, lPlatterFault);
                return new(LTurntableVerdict.LTurntableUnavailability, null);
            }
        }
    }
    internal LTurntableVerdict LPlatterEntranceDetach(LTurntableSlot lPlatterSlot)
    {
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (!_lPlatterSlots.TryGetValue(lPlatterSlot, out LPlatterSlot? lPlatterEntry)
                || (lPlatterEntry.LPlatterSlotHost is null && lPlatterEntry.LPlatterSlotPlayer is null))
            { return LTurntableVerdict.LTurntableStasis; }
            _ = LPlatterEntranceRemove(lPlatterSlot, lPlatterEntry, true);
        }
        return LTurntableVerdict.LTurntableDetachment;
    }
    internal LTurntableVerdict LPlatterEntranceOpen(
        LTurntableSlot lPlatterSlot, LTurntableSource lPlatterSource, int lPlatterToken)
    {
        if (lPlatterSource is not LTurntableClip lPlatterClip
            || string.IsNullOrWhiteSpace(lPlatterClip.LTurntableClipPath))
        { return LTurntableVerdict.LTurntableRefusal; }
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (!_lPlatterReadiness) { return LTurntableVerdict.LTurntableUnavailability; }
            LPlatterSlot lPlatterEntry = LPlatterEntranceAdd(lPlatterSlot);
            if (lPlatterEntry.LPlatterSlotHost is not { } lPlatterHost) { return LTurntableVerdict.LTurntableRefusal; }
            SynchronizationContext? lPlatterContext = lPlatterEntry.LPlatterSlotContext;
            long lPlatterGeneration = ++_lPlatterSequence; lPlatterEntry.LPlatterSlotGeneration = lPlatterGeneration;
            Task lPlatterTail = lPlatterEntry.LPlatterSlotTail;
            LPlatterEntranceAdmission?.Invoke(lPlatterSlot, lPlatterClip.LTurntableClipPath, lPlatterToken);
            lPlatterEntry.LPlatterSlotTail = Task.Run(() => LPlatterEntranceLoad(lPlatterSlot, lPlatterHost,
                lPlatterContext, lPlatterClip, lPlatterToken, lPlatterGeneration, lPlatterTail));
        }
        return LTurntableVerdict.LTurntableAcceptance;
    }
    internal LTurntableVerdict LPlatterEntrancePlay(LTurntableSlot lPlatterSlot, LTurntableMotion lPlatterMotion) =>
        LPlatterEntranceDispatch(lPlatterSlot, lPlatterMotion == LTurntableMotion.LTurntableMotionPlayback
            ? lPlatterPlayer => lPlatterPlayer.Play() : lPlatterPlayer => lPlatterPlayer.Pause());
    internal LTurntableVerdict LPlatterEntranceSeek(LTurntableSlot lPlatterSlot, TimeSpan lPlatterCursor) =>
        LPlatterEntranceDispatch(lPlatterSlot,
            lPlatterPlayer => lPlatterPlayer.SeekAccurate(LPlatterTable.LPlatterTableClamp(lPlatterCursor)));
    internal LTurntableVerdict LPlatterEntranceApply(LTurntableSlot lPlatterSlot, LTurntableSetting lPlatterSetting) =>
        lPlatterSetting switch
        {
            LTurntableLevel lPlatterLevel when double.IsFinite(lPlatterLevel.LTurntableLevelVolume) =>
                LPlatterEntranceDispatch(lPlatterSlot, lPlatterPlayer => lPlatterPlayer.Audio.Volume =
                    LPlatterTable.LPlatterTableClamp(lPlatterLevel.LTurntableLevelVolume)),
            LTurntablePreview lPlatterPreview => LPlatterEntranceApply(lPlatterSlot, lPlatterPreview),
            _ => LTurntableVerdict.LTurntableRefusal,
        };
    internal LTurntableVerdict LPlatterEntranceRelease(LTurntableSlot lPlatterSlot)
    {
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return LTurntableVerdict.LTurntableClosure; }
            if (!_lPlatterSlots.TryGetValue(lPlatterSlot, out LPlatterSlot? lPlatterEntry))
            { return LTurntableVerdict.LTurntableStasis; }
            if (lPlatterEntry.LPlatterSlotPlayer is not null)
            { _ = LPlatterEntranceRemove(lPlatterSlot, lPlatterEntry, false); }
            else if (!lPlatterEntry.LPlatterSlotTail.IsCompleted)
            { lPlatterEntry.LPlatterSlotGeneration = ++_lPlatterSequence; }
            else { return LTurntableVerdict.LTurntableStasis; }
            return LTurntableVerdict.LTurntableAcceptance;
        }
    }
    internal LTurntableReading LPlatterEntranceRead(LTurntableSlot lPlatterSlot)
    {
        Player? lPlatterPlayer;
        lock (_lPlatterGate)
            lPlatterPlayer = _lPlatterClosure
                ? null : _lPlatterSlots.GetValueOrDefault(lPlatterSlot)?.LPlatterSlotPlayer;
        if (lPlatterPlayer is null) { return new LTurntableReading(TimeSpan.Zero, false); }
        try { return LPlatterTable.LPlatterTableBuild(lPlatterPlayer.CurTime, lPlatterPlayer.Status.ToString()); }
        catch (Exception lPlatterFault)
        { LPlatterEntranceRaise(lPlatterSlot, lPlatterFault); return new(TimeSpan.Zero, false); }
    }
    internal bool LPlatterEntranceCheck(LTurntableSlot lPlatterSlot)
    {
        lock (_lPlatterGate)
            return !_lPlatterClosure && _lPlatterSlots.GetValueOrDefault(lPlatterSlot)?.LPlatterSlotHost is not null;
    }
    internal LTurntableScreen? LPlatterEntranceFind(LTurntableSlot lPlatterSlot)
    {
        FlyleafHost? lPlatterHost;
        lock (_lPlatterGate)
        { lPlatterHost = _lPlatterClosure ? null : _lPlatterSlots.GetValueOrDefault(lPlatterSlot)?.LPlatterSlotHost; }
        if (lPlatterHost is null) { return null; }
        try { return new LTurntableScreen(lPlatterHost.SurfaceHandle, lPlatterHost.OverlayHandle); }
        catch (Exception lPlatterFault) { LPlatterEntranceRaise(lPlatterSlot, lPlatterFault); return null; }
    }
    internal LTurntableVerdict LPlatterEntranceClose()
    {
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return LTurntableVerdict.LTurntableClosure; }
            _lPlatterClosure = true;
            foreach ((LTurntableSlot lPlatterSlot, LPlatterSlot lPlatterEntry) in _lPlatterSlots)
            { _ = LPlatterEntranceRemove(lPlatterSlot, lPlatterEntry, true); }
        }
        AssemblyLoadContext.Default.Resolving -= LPlatterEntranceResolve; return LTurntableVerdict.LTurntableDetachment;
    }
    private async Task LPlatterEntranceLoad(
        LTurntableSlot lPlatterSlot, FlyleafHost lPlatterHost, SynchronizationContext? lPlatterContext,
        LTurntableClip lPlatterClip, int lPlatterToken, long lPlatterGeneration, Task lPlatterTail)
    {
        LTurntableResult lPlatterOutcome = LTurntableResult.LTurntableResultFailure;
        string lPlatterMessage = string.Empty;
        try
        {
            try { await lPlatterTail; } catch (Exception) { }
            if (!LPlatterEntranceMatch(lPlatterSlot, lPlatterGeneration))
            { lPlatterOutcome = LTurntableResult.LTurntableResultCancellation; return; }
            (Player? lPlatterPlayer, lPlatterMessage) = await LPlatterEntranceDispatch(lPlatterContext, () =>
                LPlatterEntrancePrepare(
                    lPlatterSlot, lPlatterHost, lPlatterClip.LTurntableClipShade, lPlatterGeneration));
            if (!LPlatterEntranceMatch(lPlatterSlot, lPlatterGeneration))
            { lPlatterOutcome = LTurntableResult.LTurntableResultCancellation; return; }
            if (lPlatterPlayer is null) return;
            OpenCompletedArgs? lPlatterAnswer = lPlatterPlayer.Open(lPlatterClip.LTurntableClipPath);
            if (!LPlatterEntranceMatch(lPlatterSlot, lPlatterGeneration))
            { lPlatterOutcome = LTurntableResult.LTurntableResultCancellation; return; }
            if (lPlatterAnswer is null || !lPlatterAnswer.Success)
            { lPlatterMessage = lPlatterAnswer?.Error ?? string.Empty; return; }
            lPlatterOutcome = await LPlatterEntranceDispatch(lPlatterContext, () =>
            {
                if (!LPlatterEntranceMatch(lPlatterSlot, lPlatterGeneration))
                    return LTurntableResult.LTurntableResultCancellation;
                lPlatterPlayer.Pause(); lPlatterPlayer.SeekAccurate(0);
                return LTurntableResult.LTurntableResultSuccess;
            });
        }
        catch (Exception lPlatterFault) { lPlatterMessage = lPlatterFault.GetBaseException().Message; }
        finally
        {
            try
            { LPlatterEntranceAlteration?.Invoke(new(lPlatterSlot, lPlatterOutcome, lPlatterToken, lPlatterMessage)); }
            catch (Exception) { }
        }
    }
    private (Player?, string) LPlatterEntrancePrepare(
        LTurntableSlot lPlatterSlot, FlyleafHost lPlatterHost, LTurntableShade lPlatterShade, long lPlatterGeneration)
    {
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure || !_lPlatterReadiness
                || !_lPlatterSlots.TryGetValue(lPlatterSlot, out LPlatterSlot? lPlatterEntry)
                || lPlatterEntry.LPlatterSlotHost is null || lPlatterEntry.LPlatterSlotGeneration != lPlatterGeneration)
            { return (null, string.Empty); }
            if (lPlatterEntry.LPlatterSlotPlayer is { } lPlatterCurrent)
            {
                if (!ReferenceEquals(lPlatterHost.Player, lPlatterCurrent)) { lPlatterHost.Player = lPlatterCurrent; }
                return (lPlatterCurrent, string.Empty);
            }
        }
        if (!Engine.IsLoaded || Engine.FFmpeg?.Version is null || Engine.Video is null) { return (null, string.Empty); }
        Player? lPlatterPlayer = null;
        try
        {
            Config lPlatterSettings = new();
            lPlatterSettings.Player.AutoPlay = false; lPlatterSettings.Player.KeyBindings?.Keys?.Clear();
            Config.VideoConfig lPlatterVideo = lPlatterSettings.Video;
            lPlatterVideo.ClearScreen = lPlatterSlot != LTurntableSlot.LTurntableSlotStage;
            if (lPlatterShade == LTurntableShade.LTurntableShadeColour)
            { lPlatterVideo.VideoProcessor = VideoProcessors.Flyleaf; lPlatterVideo.SyncVPFilters = false; }
            lPlatterPlayer = new(lPlatterSettings);
            if (lPlatterPlayer.Config?.Video?.FLFilters is not null)
            { LPlatterTablePrepare(lPlatterPlayer.Config.Video); }
            lPlatterHost.Player = lPlatterPlayer;
        }
        catch (Exception lPlatterFault)
        { lPlatterPlayer?.Dispose(); return (null, lPlatterFault.GetBaseException().Message); }
        bool lPlatterFlag = false;
        lock (_lPlatterGate)
            if (!_lPlatterClosure && _lPlatterSlots.TryGetValue(lPlatterSlot, out LPlatterSlot? lPlatterEntry)
                && lPlatterEntry.LPlatterSlotHost is not null
                && lPlatterEntry.LPlatterSlotGeneration == lPlatterGeneration)
            { lPlatterEntry.LPlatterSlotPlayer = lPlatterPlayer; lPlatterFlag = true; }
        if (!lPlatterFlag) { lPlatterHost.Player = null; lPlatterPlayer.Dispose(); return (null, string.Empty); }
        return (lPlatterPlayer, string.Empty);
    }
    private LTurntableVerdict LPlatterEntranceApply(LTurntableSlot lPlatterSlot, LTurntablePreview lPlatterPreview) =>
        LPlatterEntranceDispatch(lPlatterSlot, lPlatterPlayer =>
        {
            Config.VideoConfig lPlatterVideo = lPlatterPlayer.Config.Video;
            lPlatterVideo.VideoProcessor = VideoProcessors.Flyleaf;
            LPlatterTableSet(lPlatterVideo, FLFilters.Brightness, lPlatterPreview.LTurntablePreviewBrightness);
            LPlatterTableSet(lPlatterVideo, FLFilters.Contrast, lPlatterPreview.LTurntablePreviewContrast);
            LPlatterTableSet(lPlatterVideo, FLFilters.Saturation, lPlatterPreview.LTurntablePreviewSaturation);
            LPlatterTableSet(lPlatterVideo, FLFilters.Hue, lPlatterPreview.LTurntablePreviewHue);
            lPlatterVideo.Rotation = uint.CreateSaturating(Math.Max(0, lPlatterPreview.LTurntablePreviewRotation));
            (lPlatterVideo.HFlip, lPlatterVideo.VFlip) =
                (lPlatterPreview.LTurntablePreviewMirror, lPlatterPreview.LTurntablePreviewInversion);
        });
    private LTurntableVerdict LPlatterEntranceDispatch(LTurntableSlot lPlatterSlot, Action<Player> lPlatterAction)
    {
        Player? lPlatterPlayer;
        lock (_lPlatterGate)
        {
            if (_lPlatterClosure) { return LTurntableVerdict.LTurntableClosure; }
            lPlatterPlayer = _lPlatterSlots.GetValueOrDefault(lPlatterSlot)?.LPlatterSlotPlayer;
        }
        if (lPlatterPlayer is null) { return LTurntableVerdict.LTurntableStasis; }
        try { lPlatterAction(lPlatterPlayer); return LTurntableVerdict.LTurntableAcceptance; }
        catch (Exception lPlatterFault)
        { LPlatterEntranceRaise(lPlatterSlot, lPlatterFault); return LTurntableVerdict.LTurntableRefusal; }
    }
    private Task LPlatterEntranceRemove(LTurntableSlot lPlatterSlot, LPlatterSlot lPlatterEntry, bool lPlatterDrop)
    {
        lPlatterEntry.LPlatterSlotGeneration = ++_lPlatterSequence;
        (Player? lPlatterPlayer, lPlatterEntry.LPlatterSlotPlayer) = (lPlatterEntry.LPlatterSlotPlayer, null);
        FlyleafHost? lPlatterHost = lPlatterDrop ? lPlatterEntry.LPlatterSlotHost : null;
        SynchronizationContext? lPlatterContext = lPlatterEntry.LPlatterSlotContext;
        if (lPlatterDrop) { (lPlatterEntry.LPlatterSlotHost, lPlatterEntry.LPlatterSlotContext) = (null, null); }
        FlyleafHost? lPlatterAnchor = lPlatterHost ?? lPlatterEntry.LPlatterSlotHost;
        Task lPlatterTail = lPlatterEntry.LPlatterSlotTail;
        return lPlatterEntry.LPlatterSlotTail = Task.Run(async () =>
        {
            try { await lPlatterTail; } catch (Exception) { }
            if (lPlatterAnchor is null) { lPlatterPlayer?.Dispose(); return; }
            try
            {
                await LPlatterEntranceDispatch(lPlatterContext, () =>
                {
                    if (lPlatterPlayer is not null)
                    {
                        if (ReferenceEquals(lPlatterAnchor.Player, lPlatterPlayer)) { lPlatterAnchor.Player = null; }
                        lPlatterPlayer.Stop(); lPlatterPlayer.Dispose();
                    }
                    if (lPlatterHost is not null)
                    { lPlatterHost.Player = null; lPlatterHost.Content = null; lPlatterHost.Dispose(); }
                });
            }
            catch (Exception lPlatterFault) { LPlatterEntranceRaise(lPlatterSlot, lPlatterFault); }
        });
    }
    private bool LPlatterEntranceMatch(LTurntableSlot lPlatterSlot, long lPlatterGeneration)
    {
        lock (_lPlatterGate)
            return !_lPlatterClosure && _lPlatterReadiness
                && _lPlatterSlots.TryGetValue(lPlatterSlot, out LPlatterSlot? lPlatterEntry)
                && lPlatterEntry.LPlatterSlotGeneration == lPlatterGeneration
                && lPlatterEntry.LPlatterSlotHost is not null;
    }
    private LPlatterSlot LPlatterEntranceAdd(LTurntableSlot lPlatterSlot)
    {
        if (!_lPlatterSlots.TryGetValue(lPlatterSlot, out LPlatterSlot? lPlatterEntry))
            _lPlatterSlots.Add(lPlatterSlot, lPlatterEntry = new LPlatterSlot());
        return lPlatterEntry;
    }
    private static Task<Item> LPlatterEntranceDispatch<Item>(
        SynchronizationContext? lPlatterContext, Func<Item> lPlatterWork)
    {
        if (lPlatterContext is null || ReferenceEquals(SynchronizationContext.Current, lPlatterContext))
        { return Task.FromResult(lPlatterWork()); }
        TaskCompletionSource<Item> lPlatterSource = new(TaskCreationOptions.RunContinuationsAsynchronously);
        lPlatterContext.Post(_ =>
        {
            try { lPlatterSource.SetResult(lPlatterWork()); }
            catch (Exception lPlatterFault) { lPlatterSource.SetException(lPlatterFault); }
        }, null);
        return lPlatterSource.Task;
    }
    private static Task LPlatterEntranceDispatch(SynchronizationContext? lPlatterContext, Action lPlatterWork) =>
        LPlatterEntranceDispatch(lPlatterContext, () => { lPlatterWork(); return true; });
    private void LPlatterEntranceRaise(LTurntableSlot lPlatterSlot, Exception lPlatterFault) =>
        LPlatterEntranceNotice?.Invoke(new(lPlatterFault.GetBaseException().Message, true));
    private static string LPlatterEntranceFind(string lPlatterFolder) =>
        Path.IsPathRooted(lPlatterFolder) && File.Exists(Path.Join(lPlatterFolder, LPlatterLibraryFile))
            ? lPlatterFolder : string.Empty;
    private static string LPlatterEntranceSeek()
    {
        foreach (string lPlatterFolder in LPlatterTable.LPlatterTableSplit(
            Environment.GetEnvironmentVariable("PATH"), Path.PathSeparator))
        {
            if (!Path.IsPathRooted(lPlatterFolder)) { continue; }
            try
            { if (Directory.EnumerateFiles(lPlatterFolder, LPlatterCodecPattern).Any()) { return lPlatterFolder; } }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
            catch (ArgumentException) { }
        }
        return string.Empty;
    }
    [MethodImpl(MethodImplOptions.NoInlining)]
    private static bool LPlatterEntranceRun(
        string lPlatterAssembly, string lPlatterLibrary, string lPlatterLevel, string lPlatterJournal)
    {
        if (!Enum.TryParse(lPlatterLevel, ignoreCase: false, out LogLevel lPlatterLog)) { return false; }
        EngineConfig lPlatterSettings = new() { UIRefresh = false, FFmpegPath = lPlatterLibrary };
        lPlatterSettings.UIRefreshInterval = LPlatterTable.LPlatterUpdateInterval;
        (lPlatterSettings.LogLevel, lPlatterSettings.LogOutput) = (lPlatterLog, lPlatterJournal);
        Engine.Start(lPlatterSettings); return Engine.IsLoaded;
    }
    private Assembly? LPlatterEntranceResolve(AssemblyLoadContext lPlatterContext, AssemblyName lPlatterName)
    {
        string lPlatterAssembly, lPlatterFallback;
        lock (_lPlatterGate) { (lPlatterAssembly, lPlatterFallback) = (_lPlatterAssembly, _lPlatterFallback); }
        string lPlatterFile = string.Concat(lPlatterName.Name, LPlatterAssemblySuffix);
        try
        {
            string lPlatterCandidate = Path.Join(lPlatterAssembly, lPlatterFile);
            if (lPlatterAssembly.Length > 0 && File.Exists(lPlatterCandidate))
                return lPlatterContext.LoadFromAssemblyPath(lPlatterCandidate);
            string lPlatterBackup = Path.Join(lPlatterFallback, lPlatterFile);
            return lPlatterFallback.Length > 0 && File.Exists(lPlatterBackup)
                ? lPlatterContext.LoadFromAssemblyPath(lPlatterBackup) : null;
        }
        catch (IOException) { return null; }
    }
}
