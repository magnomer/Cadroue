#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LChandlerOptionItem
{
    public byte lChandlerPresence;
    public LProseItem lChandlerValue;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LChandlerStatusItem
{
    public byte lChandlerInstalledFlag;
    public byte lChandlerRunningFlag;
    public double lChandlerRatio;
    public LChandlerOptionItem lChandlerLibraryFolder;
}
