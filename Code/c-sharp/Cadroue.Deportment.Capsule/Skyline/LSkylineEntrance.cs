namespace Cadroue.Capsule;

public sealed class LSkylineEntrance
{
    private LSkylineEntrance()
    {
    }

    public static LSkylineEntrance LSkylineEntranceCreate() => new();

    public IReadOnlyList<LSkylinePoint> LSkylineEntranceResolve(LSkylineQuery? lSkylineQuery) =>
        LSkylineTrace.LSkylineTraceResolve(lSkylineQuery);
}
