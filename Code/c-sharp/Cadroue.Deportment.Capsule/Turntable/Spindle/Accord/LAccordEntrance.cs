using System.Runtime.InteropServices;

namespace Cadroue.Capsule;

internal sealed class LAccordEntrance
{
    private const int LAccordNativeNumber = 5;
    private const int LAccordNativeFlag = 3;
    private const int LAccordEventAbsence = 0, LAccordEventShutdown = 1, LAccordEventOpening = 6;
    private const int LAccordEventCompletion = 7, LAccordEventReadiness = 8;
    private const long LAccordBudgetSpan = 15000;
    private const double LAccordPollSpan = 0.1;
    private readonly Dictionary<long, LAccordLink> _lAccordItems = [];
    private long _lAccordTicket;

    internal LAccordOpening LAccordEntranceStart(string lAccordPath)
    {
        if (!NativeLibrary.TryLoad(lAccordPath, out nint lAccordLibrary))
        {
            return new LAccordOpening(0, false, null);
        }

        string? lAccordMessage = null;
        long lAccordTicket = 0;
        LAccordLink? lAccordLink = null;
        try
        {
            lAccordLink = new LAccordLink(lAccordLibrary);
            if (lAccordLink.LAccordLinkContext != 0)
            {
                lock (_lAccordItems)
                {
                    _lAccordItems.Add(++_lAccordTicket, lAccordLink);
                    lAccordTicket = _lAccordTicket;
                }
            }
        }
        catch (Exception lAccordException) when (lAccordException is DllNotFoundException
            or EntryPointNotFoundException or BadImageFormatException)
        {
            lAccordMessage = lAccordException.Message;
        }
        finally
        {
            if (lAccordTicket == 0 && lAccordLink is { LAccordLinkContext: not 0 })
            {
                lAccordLink.LAccordLinkDelete();
            }
            else if (lAccordTicket == 0)
            {
                NativeLibrary.Free(lAccordLibrary);
            }
        }

        return new LAccordOpening(lAccordTicket, lAccordTicket != 0, lAccordMessage);
    }

    internal LAccordAnswer LAccordEntranceAdjust(long lAccordTicket, string lAccordName, string lAccordValue) =>
        LAccordEntranceRun(lAccordTicket,
            lAccordLink => new LAccordAnswer(true, lAccordLink.LAccordLinkOption(
                lAccordLink.LAccordLinkContext, lAccordName, lAccordValue), 0),
            new LAccordAnswer(false, 0, 0));

    internal LAccordAnswer LAccordEntranceCommit(long lAccordTicket) =>
        LAccordEntranceRun(lAccordTicket,
            lAccordLink => new LAccordAnswer(true,
                lAccordLink.LAccordLinkInitialization(lAccordLink.LAccordLinkContext), 0),
            new LAccordAnswer(false, 0, 0));

    internal LAccordAnswer LAccordEntranceDispatch(long lAccordTicket, string?[] lAccordWords) =>
        LAccordEntranceRun(lAccordTicket, lAccordLink =>
        {
            nint[] lAccordPointers = Array.ConvertAll(lAccordWords, Marshal.StringToCoTaskMemUTF8);
            try
            {
                return new LAccordAnswer(true, lAccordLink.LAccordLinkInvocation(
                    lAccordLink.LAccordLinkContext, lAccordPointers), 0);
            }
            finally
            {
                Array.ForEach(lAccordPointers, Marshal.FreeCoTaskMem);
            }
        }, new LAccordAnswer(false, 0, 0));

    internal LAccordAnswer LAccordEntranceSet(long lAccordTicket, string lAccordName, string lAccordValue) =>
        LAccordEntranceRun(lAccordTicket,
            lAccordLink => new LAccordAnswer(true, lAccordLink.LAccordLinkProperty(
                lAccordLink.LAccordLinkContext, lAccordName, lAccordValue), 0),
            new LAccordAnswer(false, 0, 0));

    internal LAccordAnswer LAccordEntranceRead(long lAccordTicket, string lAccordName) =>
        LAccordEntranceRun(lAccordTicket, lAccordLink =>
        {
            int lAccordResult = lAccordLink.LAccordLinkNumber(lAccordLink.LAccordLinkContext,
                lAccordName, LAccordNativeNumber, out double lAccordNumber);
            return new LAccordAnswer(true, lAccordResult, lAccordNumber);
        }, new LAccordAnswer(false, 0, 0));

    internal LAccordAnswer LAccordEntranceCheck(long lAccordTicket, string lAccordName) =>
        LAccordEntranceRun(lAccordTicket, lAccordLink =>
        {
            int lAccordResult = lAccordLink.LAccordLinkFlag(lAccordLink.LAccordLinkContext,
                lAccordName, LAccordNativeFlag, out int lAccordFlag);
            return new LAccordAnswer(true, lAccordResult, lAccordFlag);
        }, new LAccordAnswer(false, 0, 0));

    internal LAccordAnswer LAccordEntranceSeek(long lAccordTicket, double lAccordSpan) =>
        LAccordEntranceRun(lAccordTicket, lAccordLink =>
        {
            nint lAccordPointer = lAccordLink.LAccordLinkEvent(lAccordLink.LAccordLinkContext, lAccordSpan);
            return lAccordPointer != IntPtr.Zero
                ? new LAccordAnswer(true, Marshal.ReadInt32(lAccordPointer), 0)
                : new LAccordAnswer(false, 0, 0);
        }, new LAccordAnswer(false, 0, 0));

    internal Action? LAccordEntranceRemove(long lAccordTicket)
    {
        lock (_lAccordItems)
        {
            return _lAccordItems.Remove(lAccordTicket, out LAccordLink? lAccordLink)
                ? lAccordLink.LAccordLinkDelete
                : null;
        }
    }

    internal (LTurntableResult, string) LAccordEntranceLoad(
        long lAccordTicket, string lAccordPath, Func<bool> lAccordGuard)
    {
        long lAccordDeadline = Environment.TickCount64 + LAccordBudgetSpan;
        while (true)
        {
            if (!lAccordGuard()) { return (LTurntableResult.LTurntableResultCancellation, string.Empty); }
            LAccordAnswer lAccordDrain = LAccordEntranceSeek(lAccordTicket, 0);
            if (!lAccordDrain.LAccordAnswerPresence || lAccordDrain.LAccordAnswerResult == LAccordEventShutdown
                || Environment.TickCount64 >= lAccordDeadline)
            { return (LTurntableResult.LTurntableResultFailure, "mpv timed out before loading."); }
            if (lAccordDrain.LAccordAnswerResult == LAccordEventAbsence) { break; }
        }

        LAccordAnswer lAccordCommand = LAccordEntranceDispatch(lAccordTicket, ["loadfile", lAccordPath, null]);
        if (!lAccordCommand.LAccordAnswerPresence || lAccordCommand.LAccordAnswerResult < 0)
        { return (LTurntableResult.LTurntableResultFailure, "mpv loadfile failed."); }
        bool lAccordOnset = false;
        while (true)
        {
            if (!lAccordGuard()) { return (LTurntableResult.LTurntableResultCancellation, string.Empty); }
            LAccordAnswer lAccordEvent = LAccordEntranceSeek(lAccordTicket, LAccordPollSpan);
            int lAccordCode = lAccordEvent.LAccordAnswerPresence
                ? lAccordEvent.LAccordAnswerResult : LAccordEventShutdown;
            if (lAccordCode == LAccordEventReadiness)
            { return (LTurntableResult.LTurntableResultSuccess, string.Empty); }
            if (lAccordCode == LAccordEventShutdown || (lAccordOnset && lAccordCode == LAccordEventCompletion)
                || Environment.TickCount64 >= lAccordDeadline)
            { return (LTurntableResult.LTurntableResultFailure, "mpv did not reach loaded state within 15s."); }
            lAccordOnset |= lAccordCode == LAccordEventOpening;
        }
    }

    private Item LAccordEntranceRun<Item>(
        long lAccordTicket, Func<LAccordLink, Item> lAccordAction, Item lAccordFallback)
    {
        LAccordLink? lAccordLink;
        lock (_lAccordItems)
        {
            lAccordLink = _lAccordItems.GetValueOrDefault(lAccordTicket);
            lAccordLink?.LAccordLinkClaim();
        }

        if (lAccordLink is null) { return lAccordFallback; }
        try { return lAccordAction(lAccordLink); }
        finally { lAccordLink.LAccordLinkRelease(); }
    }

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate nint LAccordCreation();

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int LAccordInitialization(nint lAccordContext);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int LAccordAssignment(nint lAccordContext,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string lAccordName,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string lAccordValue);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int LAccordInvocation(nint lAccordContext, nint[] lAccordArguments);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int LAccordNumber(nint lAccordContext,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string lAccordName, int lAccordKind, out double lAccordNumber);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate int LAccordFlag(nint lAccordContext,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string lAccordName, int lAccordKind, out int lAccordFlag);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate nint LAccordEvent(nint lAccordContext, double lAccordTimeout);

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)]
    private delegate void LAccordDisposal(nint lAccordContext);

    private sealed class LAccordLink
    {
        private readonly ReaderWriterLockSlim _lAccordLinkGate = new();
        private bool _lAccordLinkClosure;

        internal LAccordLink(nint lAccordLibrary)
        {
            LAccordLinkLibrary = lAccordLibrary;
            LAccordLinkInitialization = LAccordLinkAttach<LAccordInitialization>("mpv_initialize");
            LAccordLinkOption = LAccordLinkAttach<LAccordAssignment>("mpv_set_option_string");
            LAccordLinkProperty = LAccordLinkAttach<LAccordAssignment>("mpv_set_property_string");
            LAccordLinkInvocation = LAccordLinkAttach<LAccordInvocation>("mpv_command");
            LAccordLinkNumber = LAccordLinkAttach<LAccordNumber>("mpv_get_property");
            LAccordLinkFlag = LAccordLinkAttach<LAccordFlag>("mpv_get_property");
            LAccordLinkEvent = LAccordLinkAttach<LAccordEvent>("mpv_wait_event");
            LAccordLinkTeardown = LAccordLinkAttach<LAccordDisposal>("mpv_terminate_destroy");
            LAccordLinkContext = LAccordLinkAttach<LAccordCreation>("mpv_create")();
        }

        internal nint LAccordLinkLibrary { get; }
        internal nint LAccordLinkContext { get; }
        internal LAccordInitialization LAccordLinkInitialization { get; }
        internal LAccordAssignment LAccordLinkOption { get; }
        internal LAccordAssignment LAccordLinkProperty { get; }
        internal LAccordInvocation LAccordLinkInvocation { get; }
        internal LAccordNumber LAccordLinkNumber { get; }
        internal LAccordFlag LAccordLinkFlag { get; }
        internal LAccordEvent LAccordLinkEvent { get; }
        internal LAccordDisposal LAccordLinkTeardown { get; }

        internal void LAccordLinkClaim() => _lAccordLinkGate.EnterReadLock();

        internal void LAccordLinkRelease() => _lAccordLinkGate.ExitReadLock();

        internal void LAccordLinkDelete()
        {
            _lAccordLinkGate.EnterWriteLock();
            try
            {
                if (_lAccordLinkClosure) { return; }
                _lAccordLinkClosure = true;
                LAccordLinkTeardown(LAccordLinkContext);
                NativeLibrary.Free(LAccordLinkLibrary);
            }
            finally { _lAccordLinkGate.ExitWriteLock(); }
            _lAccordLinkGate.Dispose();
        }

        private Item LAccordLinkAttach<Item>(string lAccordName) where Item : Delegate =>
            Marshal.GetDelegateForFunctionPointer<Item>(NativeLibrary.GetExport(LAccordLinkLibrary, lAccordName));
    }
}
