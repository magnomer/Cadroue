#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LSpectrumEntryItem
{
    public LProseItem lSpectrumEntryKey;
    public byte lSpectrumStockFlag;
    public byte lSpectrumRemovableFlag;
    public LProseItem* lSpectrumColorPointer;
    public nuint lSpectrumColorCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LSpectrumCollectionItem
{
    public LProseItem lSpectrumCollectionFolder;
    public LSpectrumEntryItem* lSpectrumEntryPointer;
    public nuint lSpectrumEntryCount;
}

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LSpectrumColorsItem
{
    public LProseItem* lSpectrumColorPointer;
    public nuint lSpectrumColorCount;
}
