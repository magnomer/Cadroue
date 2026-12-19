#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

internal static class LSpectrumReader
{
    [UnmanagedCallersOnly]
    internal static unsafe void LSpectrumCollectionAccept(
        nint lSpectrumContext, LSpectrumCollectionItem* lSpectrumItem) =>
        GCHandle<LConductBox<(bool, LSpectrumCollection)>>.FromIntPtr(lSpectrumContext).Target.lConductValue =
            (true, LSpectrumCollectionRead(in *lSpectrumItem));

    [UnmanagedCallersOnly]
    internal static unsafe void LSpectrumColorsAccept(nint lSpectrumContext, LSpectrumColorsItem* lSpectrumItem) =>
        GCHandle<LConductBox<(bool, string[])>>.FromIntPtr(lSpectrumContext).Target.lConductValue =
            (true, LSpectrumEntrance.LSpectrumArrayRead(
                lSpectrumItem->lSpectrumColorPointer, lSpectrumItem->lSpectrumColorCount));

    private static unsafe LSpectrumCollection LSpectrumCollectionRead(
        ref readonly LSpectrumCollectionItem lSpectrumData) =>
        new(
            LSpectrumEntrance.LSpectrumStringRead(lSpectrumData.lSpectrumCollectionFolder),
            LSpectrumEntrance.LSpectrumEntriesRead(
                lSpectrumData.lSpectrumEntryPointer,
                lSpectrumData.lSpectrumEntryCount,
                &LSpectrumEntryRead));

    private static unsafe LSpectrumEntry LSpectrumEntryRead(LSpectrumEntryItem lSpectrumItem) =>
        new(
            LSpectrumEntrance.LSpectrumStringRead(lSpectrumItem.lSpectrumEntryKey),
            lSpectrumItem.lSpectrumStockFlag != 0,
            lSpectrumItem.lSpectrumRemovableFlag != 0,
            LSpectrumEntrance.LSpectrumArrayRead(
                lSpectrumItem.lSpectrumColorPointer,
                lSpectrumItem.lSpectrumColorCount));
}
