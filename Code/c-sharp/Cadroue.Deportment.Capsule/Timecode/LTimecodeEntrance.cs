namespace Cadroue.Capsule;

public sealed class LTimecodeEntrance
{
    private LTimecodeEntrance()
    {
    }

    public static LTimecodeEntrance LTimecodeEntranceCreate() => new();

    public LTimecodePlacement LTimecodeEntranceMeasure(LTimecodeSurface lTimecodeSurface) =>
        LTimecodeSpan.LTimecodeSpanMeasure(lTimecodeSurface);

    public TimeSpan LTimecodeMomentRead(TimeSpan lTimecodeOrigin, TimeSpan lTimecodeLimit, double lTimecodeRatio) =>
        lTimecodeOrigin + (lTimecodeLimit - lTimecodeOrigin) * lTimecodeRatio;

    public (TimeSpan, TimeSpan) LTimecodeRangeRead(
        TimeSpan lTimecodeDuration, TimeSpan lTimecodeCenter, TimeSpan lTimecodeSpan, int lTimecodeScale)
    {
        double lTimecodeFactor = Math.Pow(2, -Math.Clamp(lTimecodeScale, -32, 32));
        TimeSpan lTimecodeWidth = TimeSpan.FromTicks(long.CreateChecked(Math.Clamp(
            lTimecodeSpan.Ticks * lTimecodeFactor, 1d, lTimecodeDuration.Ticks)));
        TimeSpan lTimecodeOrigin = TimeSpan.FromTicks(Math.Clamp(
            lTimecodeCenter.Ticks - lTimecodeWidth.Ticks / 2, 0, (lTimecodeDuration - lTimecodeWidth).Ticks));
        return (lTimecodeOrigin, lTimecodeOrigin + lTimecodeWidth);
    }
}
