#nullable enable

using System;
using System.Runtime.InteropServices;
using System.Text;

namespace Cadroue.Reception;

public static class LProseEntrance
{
    public static unsafe string LProseRead(byte* lProseBytes, nuint lProseLength) =>
        Encoding.UTF8.GetString(new ReadOnlySpan<byte>(lProseBytes, int.CreateChecked(lProseLength)));

    internal static unsafe string LProseRead(LProseItem lProseItem) =>
        LProseRead(lProseItem.lProseByte, lProseItem.lProseLength);

    internal static unsafe string[] LProseArrayRead(LProseItem* lProsePointer, nuint lProseCount) =>
        LProseArrayRead<LProseItem, string>(lProsePointer, lProseCount, &LProseRead);

    internal static unsafe Value[] LProseArrayRead<Item, Value>(
        Item* lProsePointer, nuint lProseCount, delegate*<Item, Value> lProseReader)
        where Item : unmanaged
    {
        Value[] lProseList = new Value[int.CreateChecked(lProseCount)];
        foreach (ref Value lProseValue in lProseList.AsSpan())
        {
            lProseValue = lProseReader(*lProsePointer++);
        }
        return lProseList;
    }

    internal static (char[], nuint[]) LProsePathsBuild(ReadOnlySpan<string> lProsePaths)
    {
        nuint[] lProseLengths = new nuint[lProsePaths.Length];
        int lProseTotal = 0;
        var lProseInput = lProsePaths.GetEnumerator();
        foreach (ref nuint lProseSize in lProseLengths.AsSpan())
        {
            lProseInput.MoveNext();
            int lProseLength = lProseInput.Current.Length;
            lProseSize = nuint.CreateChecked(lProseLength);
            lProseTotal = checked(lProseTotal + lProseLength);
        }
        char[] lProseUnits = new char[lProseTotal];
        int lProseOffset = 0;
        foreach (string lProsePath in lProsePaths)
        {
            lProsePath.CopyTo(lProseUnits.AsSpan(lProseOffset));
            lProseOffset += lProsePath.Length;
        }
        return (lProseUnits, lProseLengths);
    }

    [UnmanagedCallersOnly]
    public static unsafe void LProseAccept(nint lProseContext, byte* lProseByte, nuint lProseLength) =>
        GCHandle<LProseSlot>.FromIntPtr(lProseContext).Target.LProseValue =
            LProseRead(lProseByte, lProseLength);
}
