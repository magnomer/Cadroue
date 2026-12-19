namespace Cadroue.Capsule;

public sealed record LSkylineQuery(
    double LSkylineQueryAbscissa,
    double LSkylineQueryMiddle,
    double LSkylineQueryReach,
    IReadOnlyList<ushort> LSkylineQueryLevels);

public readonly record struct LSkylinePoint(double LSkylinePointAbscissa, double LSkylinePointOrdinate);
