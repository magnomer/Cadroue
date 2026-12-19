using System;

namespace Cadroue.Reception;

public static class LHourglassEntrance
{
    private const ulong LHourglassNanoseconds = 100UL;

    public static LHourglassParts LHourglassWrite(TimeSpan lHourglassSpan)
    {
        UInt128 lHourglassTotal = UInt128.CreateChecked(lHourglassSpan.Ticks) * LHourglassNanoseconds;
        return new LHourglassParts(
            ulong.CreateTruncating(lHourglassTotal),
            ulong.CreateTruncating(lHourglassTotal >> 64));
    }

    public static LHourglassReading LHourglassRead(ulong lHourglassLowWord, ulong lHourglassHighWord)
    {
        UInt128 lHourglassTotal =
            (UInt128.CreateChecked(lHourglassHighWord) << 64) | UInt128.CreateChecked(lHourglassLowWord);
        (UInt128 lHourglassTicks, UInt128 lHourglassRemainder) =
            UInt128.DivRem(lHourglassTotal, LHourglassNanoseconds);
        return new LHourglassReading(
            TimeSpan.FromTicks(long.CreateChecked(lHourglassTicks)),
            byte.CreateChecked(lHourglassRemainder));
    }
}
