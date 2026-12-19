using System.Runtime.CompilerServices;

namespace Cadroue.Capsule;

public sealed class LClockEntrance
{
    private LClockEntrance() { }

    public static LClockEntrance LClockEntranceCreate() => new();

    public Action LClockEntranceStart(LClockSpan lClockSpan, Action lClockAction)
    {
        CancellationTokenSource lClockSource = new();
        CancellationToken lClockToken = lClockSource.Token;
        StrongBox<int> lClockState = new(0);
        _ = LClockDelayRun(
            lClockSpan.LClockSpanDuration,
            lClockAction,
            lClockSource,
            lClockToken,
            lClockState);
        return () =>
        {
            if (Interlocked.CompareExchange(ref lClockState.Value, 1, 0) != 0) { return; }
            try
            {
                lClockSource.Cancel();
            }
            finally
            {
                if (Interlocked.CompareExchange(ref lClockState.Value, 2, 1) != 1)
                {
                    lClockSource.Dispose();
                }
            }
        };
    }

    private static async Task LClockDelayRun(
        TimeSpan lClockSpan,
        Action lClockAction,
        CancellationTokenSource lClockSource,
        CancellationToken lClockToken,
        StrongBox<int> lClockState)
    {
        try
        {
            await Task.Delay(lClockSpan, lClockToken);
            if (!lClockToken.IsCancellationRequested) { lClockAction(); }
        }
        catch (OperationCanceledException) { }
        finally
        {
            if (Interlocked.Exchange(ref lClockState.Value, 3) != 1)
            {
                lClockSource.Dispose();
            }
        }
    }
}
