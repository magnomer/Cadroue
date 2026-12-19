namespace Cadroue.Capsule;

public abstract record LNumeralQuantity;
public sealed record LNumeralSpan(TimeSpan LNumeralSpanValue, LNumeralClock LNumeralSpanMode) : LNumeralQuantity;

public enum LNumeralClock
{
    LNumeralDuration,
}
