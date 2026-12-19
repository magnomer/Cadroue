using System.Runtime.InteropServices;

#nullable enable

namespace Cadroue.Reception;

public sealed class LProseSlot
{
    public string LProseValue { get; set; } = string.Empty;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LProseItem
{
    public byte* lProseByte;
    public nuint lProseLength;
}
