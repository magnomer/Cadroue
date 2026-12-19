#nullable enable

using System;
using System.Buffers.Binary;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace Cadroue.Reception;

public sealed class LConductEntrance(Action<LConductOperation> lConductAccess)
{
    public static unsafe LConductEntrance LConductEntranceCreate(LConductSession lConductSession) =>
        new(lConductOperation => lConductOperation(lConductSession.LConductPointer));

    public static unsafe LConductEntry LConductEntryRead(nint lConductLibrary) => new()
    {
        LConductCloseEntry = (delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>,
            LConductCloseAnswer>)
            NativeLibrary.GetExport(lConductLibrary, "conduct_close"),
        LConductOpenEntry = (delegate* unmanaged<nint, delegate* unmanaged<nint, LConductNoticeKind, byte*, nuint,
            void>, delegate* unmanaged<nint, nint, void>, void*>)
            NativeLibrary.GetExport(lConductLibrary, "conduct_open"),
        LConductReleaseEntry = (delegate* unmanaged<void*, void>)
            NativeLibrary.GetExport(lConductLibrary, "conduct_release"),
        LConductWakeEntry = (delegate* unmanaged<void*, nint, void>)
            NativeLibrary.GetExport(lConductLibrary, "conduct_wake_run"),
    };

    public static void LConductStreamRead(byte[] lConductPayload, Action<Guid, byte> lConductAction) =>
        lConductAction(LIdentityEntrance.LIdentityRead(lConductPayload.AsSpan(0, 16)),
            MemoryMarshal.Read<byte>(lConductPayload.AsSpan(16)));

    public static Guid LConductIntakeRead(byte[] lConductPayload) =>
        LIdentityEntrance.LIdentityRead(lConductPayload.AsSpan(0, 16));

    public static LWatchmanWakeEvent LConductDetectorRead(byte[] lConductPayload)
    {
        ReadOnlySpan<byte> lConductSpan = lConductPayload.AsSpan();
        Guid lWatchmanTab = LIdentityEntrance.LIdentityRead(lConductSpan.Slice(0, 16));
        ulong lWatchmanOpening = BinaryPrimitives.ReadUInt64LittleEndian(lConductSpan.Slice(16, 8));
        LWatchmanWakeKind lWatchmanKind = MemoryMarshal.Read<LWatchmanWakeKind>(lConductSpan.Slice(24, 1));
        int lConductOffset = 25;
        LWatchmanExit? lWatchmanExit = null;
        if (MemoryMarshal.Read<byte>(lConductSpan.Slice(lConductOffset++, 1)) != 0)
        {
            int lWatchmanCode = BinaryPrimitives.ReadInt32LittleEndian(lConductSpan.Slice(lConductOffset, 4));
            lConductOffset += 4;
            bool lWatchmanVisibility = MemoryMarshal.Read<byte>(lConductSpan.Slice(lConductOffset++, 1)) != 0;
            int lWatchmanKeyLength = int.CreateChecked(
                BinaryPrimitives.ReadUInt32LittleEndian(lConductSpan.Slice(lConductOffset, 4)));
            lConductOffset += 4;
            string lWatchmanKey = Encoding.UTF8.GetString(lConductSpan.Slice(lConductOffset, lWatchmanKeyLength));
            lConductOffset += lWatchmanKeyLength;
            string? lWatchmanSymbol = null;
            if (MemoryMarshal.Read<byte>(lConductSpan.Slice(lConductOffset++, 1)) != 0)
            {
                int lWatchmanSymbolLength = int.CreateChecked(
                    BinaryPrimitives.ReadUInt32LittleEndian(lConductSpan.Slice(lConductOffset, 4)));
                lConductOffset += 4;
                lWatchmanSymbol = Encoding.UTF8.GetString(lConductSpan.Slice(lConductOffset, lWatchmanSymbolLength));
                lConductOffset += lWatchmanSymbolLength;
            }
            lWatchmanExit = new LWatchmanExit(
                lWatchmanCode, lWatchmanKey, lWatchmanSymbol, lWatchmanVisibility);
        }
        string lWatchmanDetail = Encoding.UTF8.GetString(lConductSpan.Slice(lConductOffset));
        return new(lWatchmanTab, lWatchmanOpening, lWatchmanKind, lWatchmanDetail, lWatchmanExit);
    }

    public void LConductEntranceRun(LConductOperation lConductOperation) =>
        lConductAccess(lConductOperation);

    internal unsafe delegate Verdict LConductTabAction<Verdict>(void* lConductSession, byte* lConductBytes);

    internal unsafe Verdict LConductTabRun<Verdict>(Guid lConductTab, LConductTabAction<Verdict> lConductAction)
        where Verdict : unmanaged
    {
        Verdict lConductVerdict = default;
        LConductEntranceRun(lConductSession =>
        {
            Span<byte> lIdentityBuffer = stackalloc byte[16];
            LIdentityEntrance.LIdentityWrite(lConductTab, lIdentityBuffer);
            fixed (byte* lConductBytes = lIdentityBuffer)
                lConductVerdict = lConductAction(lConductSession, lConductBytes);
        });
        return lConductVerdict;
    }

    internal unsafe delegate Verdict LConductPathsAction<Verdict>(
        void* lConductSession, byte* lConductBytes, char* lConductUnits, nuint* lConductLengths, nuint lConductCount);

    internal unsafe Verdict LConductPathsRun<Verdict>(
        Guid lConductTab, ReadOnlySpan<string> lConductPaths, LConductPathsAction<Verdict> lConductAction)
        where Verdict : unmanaged
    {
        (char[] lConductUnits, nuint[] lConductLengths) = LProseEntrance.LProsePathsBuild(lConductPaths);
        return LConductTabRun(lConductTab, (lConductSession, lConductBytes) =>
        {
            fixed (char* lConductUnitPointer = lConductUnits)
            fixed (nuint* lConductLengthPointer = lConductLengths)
            {
                return lConductAction(lConductSession, lConductBytes, lConductUnitPointer,
                    lConductLengthPointer, nuint.CreateChecked(lConductLengths.Length));
            }
        });
    }

    public static unsafe LConductSession LConductOpen(
        LConductEntry lConductEntry,
        SynchronizationContext lConductContext,
        LConductNoticeSink lConductNotice,
        LConductWakeSink lConductWake)
    {
        LConductSlot lConductSlot = new(lConductContext, lConductNotice, lConductWake);
        GCHandle<LConductSlot> lConductPin = new(lConductSlot);
        void* lConductPointer = lConductEntry.LConductOpenEntry(
            GCHandle<LConductSlot>.ToIntPtr(lConductPin),
            &LConductNoticeAccept,
            &LConductWakeAccept);
        return new LConductSession(lConductPointer, lConductPin);
    }

    public static unsafe LConductCloseReply LConductClose(
        LConductEntry lConductEntry, LConductSession lConductSession)
    {
        LProseSlot lProseSlot = new();
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        LConductCloseAnswer lConductAnswer = lConductEntry.LConductCloseEntry(
            lConductSession.LConductPointer,
            GCHandle<LProseSlot>.ToIntPtr(lProsePin),
            &LProseEntrance.LProseAccept);
        return new LConductCloseReply(lConductAnswer, lProseSlot.LProseValue);
    }

    public static unsafe void LConductRelease(
        LConductEntry lConductEntry, LConductSession lConductSession)
    {
        lConductEntry.LConductReleaseEntry(lConductSession.LConductPointer);
        lConductSession.LConductPin.Dispose();
    }

    public static unsafe void LConductWakeRun(
        LConductEntry lConductEntry, LConductSession lConductSession, nint lConductWake) =>
        lConductEntry.LConductWakeEntry(lConductSession.LConductPointer, lConductWake);

    [UnmanagedCallersOnly]
    private static unsafe void LConductNoticeAccept(
        nint lConductContext, LConductNoticeKind lConductKind, byte* lConductData, nuint lConductLength)
    {
        byte[] lConductPayload = new ReadOnlySpan<byte>(lConductData, (int)lConductLength).ToArray();
        LConductNotice lConductNotice = new(lConductKind, lConductPayload);
        LConductSlot lConductSlot = GCHandle<LConductSlot>.FromIntPtr(lConductContext).Target;
        lConductSlot.LConductContext.Post(
            _ => lConductSlot.LConductNotice(lConductNotice), null);
    }

    [UnmanagedCallersOnly]
    private static void LConductWakeAccept(nint lConductContext, nint lConductWake)
    {
        LConductSlot lConductSlot = GCHandle<LConductSlot>.FromIntPtr(lConductContext).Target;
        lConductSlot.LConductContext.Post(_ => lConductSlot.LConductWake(lConductWake), null);
    }
}
