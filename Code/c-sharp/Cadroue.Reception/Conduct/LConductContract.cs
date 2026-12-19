#nullable enable

using System;
using System.Runtime.InteropServices;
using System.Threading;

namespace Cadroue.Reception;

public unsafe delegate void LConductOperation(void* lConductSession);

public enum LConductNoticeKind : byte
{
    LConductNoticeStartup = 1,
    LConductNoticeTab = 3,
    LConductNoticeBatch = 5,
    LConductNoticeIntake = 6,
    LFootageWakeNotice = 7,
    LRoundsmanWakeNotice = 8,
    LMilestoneWakeNotice = 9,
    LSalveWakeNotice = 10,
    LWatchmanWakeNotice = 11,
    LSeismographWakeNotice = 12,
    LBlueprintWakeNotice = 13,
    LSortieWakeNotice = 14,
    LForemanWakeNotice = 15,
    LConductNoticeAdvisory = 16,
    LRegimenWakeNotice = 17,
    LChandlerWakeNotice = 18
}

public readonly record struct LConductNotice(
    LConductNoticeKind LConductNoticeKind,
    byte[] LConductPayload);

public enum LWatchmanWakeKind : byte
{
    LWatchmanWakeFraction = 1,
    LWatchmanWakeCancellation = 2,
    LWatchmanWakeCeiling = 3,
    LWatchmanWakeFailure = 4,
    LWatchmanWakeCompletion = 5
}

public readonly record struct LWatchmanExit(
    int LWatchmanExitCode,
    string LWatchmanExitKey,
    string? LWatchmanExitSymbol,
    bool LWatchmanExitVisibility);

public readonly record struct LWatchmanWakeEvent(
    Guid LWatchmanTab,
    ulong LWatchmanOpening,
    LWatchmanWakeKind LWatchmanWakeKind,
    string LWatchmanDetail,
    LWatchmanExit? LWatchmanExit);

public delegate void LConductNoticeSink(LConductNotice lConductNotice);

public delegate void LConductWakeSink(nint lConductWake);

public sealed class LConductSlot(
    SynchronizationContext lConductContext,
    LConductNoticeSink lConductNotice,
    LConductWakeSink lConductWake)
{
    public SynchronizationContext LConductContext { get; } = lConductContext;

    public LConductNoticeSink LConductNotice { get; } = lConductNotice;

    public LConductWakeSink LConductWake { get; } = lConductWake;
}

public sealed unsafe class LConductSession(
    void* lConductPointer,
    GCHandle<LConductSlot> lConductPin)
{
    public void* LConductPointer { get; } = lConductPointer;

    public GCHandle<LConductSlot> LConductPin { get; } = lConductPin;
}

public enum LConductCloseAnswer : byte
{
    LConductCloseAcceptance = 1,
    LConductCloseOccupancy = 3
}

public readonly record struct LConductCloseReply(
    LConductCloseAnswer LConductCloseAnswer,
    string LConductDetail);

internal sealed class LConductBox<Value>
{
    public Value? lConductValue;
}

public readonly unsafe struct LConductEntry
{
    public delegate* unmanaged<
        nint,
        delegate* unmanaged<nint, LConductNoticeKind, byte*, nuint, void>,
        delegate* unmanaged<nint, nint, void>,
        void*>
        LConductOpenEntry
    { get; init; }

    public delegate* unmanaged<
        void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LConductCloseAnswer>
        LConductCloseEntry
    { get; init; }

    public delegate* unmanaged<void*, void> LConductReleaseEntry { get; init; }

    public delegate* unmanaged<void*, nint, void> LConductWakeEntry { get; init; }
}
