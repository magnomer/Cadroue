namespace Cadroue.Deportment;

public sealed record QIgnitionOrder(string[] QIgnitionArgument, Version? QIgnitionVersion);

public enum QIgnitionFaultMode
{
    QIgnitionFaultSummary,
    QIgnitionFaultSweep,
    QIgnitionFaultDetail,
}

public delegate string QIgnitionFaultReader(
    QIgnitionFaultMode qIgnitionMode,
    int qIgnitionCode,
    string qIgnitionKey,
    string? qIgnitionSymbol,
    bool qIgnitionVisibility,
    string qIgnitionDetail);
