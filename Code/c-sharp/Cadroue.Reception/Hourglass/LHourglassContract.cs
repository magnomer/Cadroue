using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

[StructLayout(LayoutKind.Sequential)]
public struct LHourglassPair
{
    public ulong lHourglassLowWord;
    public ulong lHourglassHighWord;
}

public readonly record struct LHourglassParts(ulong LHourglassLowWord, ulong LHourglassHighWord);

public readonly record struct LHourglassReading(TimeSpan LHourglassSpan, byte LHourglassRemainder);
