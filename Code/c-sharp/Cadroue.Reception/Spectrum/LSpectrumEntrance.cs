#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LSpectrumEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LSpectrumCollectionItem*, void>,
        void> LSpectrumCollectionEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, nint,
        delegate* unmanaged<nint, LSpectrumColorsItem*, void>, void> LSpectrumColorsEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LSpectrumVerdict> LSpectrumImportEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, char*, nuint,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LSpectrumVerdict> LSpectrumExportEntry;
    private readonly delegate* unmanaged<void*, char*, nuint,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LSpectrumVerdict> LSpectrumRemoveEntry;

    private LSpectrumEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LSpectrumCollectionEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LSpectrumCollectionItem*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "spectrum_collection_read");
        LSpectrumColorsEntry = (delegate* unmanaged<
            void*, char*, nuint, nint, delegate* unmanaged<nint, LSpectrumColorsItem*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "spectrum_colors_read");
        LSpectrumImportEntry = (delegate* unmanaged<
            void*, char*, nuint, nint, delegate* unmanaged<nint, byte*, nuint, void>, LSpectrumVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "spectrum_file_import");
        LSpectrumExportEntry = (delegate* unmanaged<
            void*, char*, nuint, char*, nuint,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LSpectrumVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "spectrum_file_export");
        LSpectrumRemoveEntry = (delegate* unmanaged<
            void*, char*, nuint,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LSpectrumVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "spectrum_entry_remove");
    }

    public static LSpectrumEntrance LSpectrumEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public LSpectrumCollectionReply LSpectrumCollectionRead()
    {
        LConductBox<(bool, LSpectrumCollection)> lSpectrumSlot = new()
        {
            lConductValue = (false, new LSpectrumCollection(string.Empty, []))
        };
        using GCHandle<LConductBox<(bool, LSpectrumCollection)>> lSpectrumPin = new(lSpectrumSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LSpectrumCollectionEntry(
                lConductSession,
                GCHandle<LConductBox<(bool, LSpectrumCollection)>>.ToIntPtr(lSpectrumPin),
                &LSpectrumReader.LSpectrumCollectionAccept));
        return new LSpectrumCollectionReply(lSpectrumSlot.lConductValue.Item1, lSpectrumSlot.lConductValue.Item2);
    }

    public LSpectrumColorsReply LSpectrumColorsRead(string lSpectrumKey)
    {
        LConductBox<(bool, string[])> lSpectrumSlot = new() { lConductValue = (false, []) };
        using GCHandle<LConductBox<(bool, string[])>> lSpectrumPin = new(lSpectrumSlot);
        fixed (char* lSpectrumKeyPointer = lSpectrumKey)
        {
            char* lSpectrumKeyUnit = lSpectrumKeyPointer;
            nuint lSpectrumKeyLength = nuint.CreateChecked(lSpectrumKey.Length);
            lConductEntrance.LConductEntranceRun(lConductSession =>
                LSpectrumColorsEntry(
                    lConductSession,
                    lSpectrumKeyUnit,
                    lSpectrumKeyLength,
                    GCHandle<LConductBox<(bool, string[])>>.ToIntPtr(lSpectrumPin),
                    &LSpectrumReader.LSpectrumColorsAccept));
        }
        return new LSpectrumColorsReply(lSpectrumSlot.lConductValue.Item1, lSpectrumSlot.lConductValue.Item2);
    }

    public LSpectrumImportReply LSpectrumImportRun(string lSpectrumSource)
    {
        LProseSlot lSpectrumResultSlot = new();
        LSpectrumVerdict lSpectrumVerdict = default;
        using GCHandle<LProseSlot> lSpectrumResultPin = new(lSpectrumResultSlot);
        fixed (char* lSpectrumSourcePointer = lSpectrumSource)
        {
            char* lSpectrumSourceUnit = lSpectrumSourcePointer;
            nuint lSpectrumSourceLength = nuint.CreateChecked(lSpectrumSource.Length);
            lConductEntrance.LConductEntranceRun(lConductSession =>
                lSpectrumVerdict = LSpectrumImportEntry(
                    lConductSession,
                    lSpectrumSourceUnit,
                    lSpectrumSourceLength,
                    GCHandle<LProseSlot>.ToIntPtr(lSpectrumResultPin),
                    &LProseEntrance.LProseAccept));
        }
        return new LSpectrumImportReply(lSpectrumVerdict, lSpectrumResultSlot.LProseValue);
    }

    public LSpectrumReply LSpectrumExportRun(string lSpectrumKey, string lSpectrumTarget)
    {
        LProseSlot lProseSlot = new();
        LSpectrumVerdict lSpectrumVerdict = default;
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        fixed (char* lSpectrumKeyPointer = lSpectrumKey)
        fixed (char* lSpectrumTargetPointer = lSpectrumTarget)
        {
            char* lSpectrumKeyUnit = lSpectrumKeyPointer;
            char* lSpectrumTargetUnit = lSpectrumTargetPointer;
            nuint lSpectrumKeyLength = nuint.CreateChecked(lSpectrumKey.Length);
            nuint lSpectrumTargetLength = nuint.CreateChecked(lSpectrumTarget.Length);
            lConductEntrance.LConductEntranceRun(lConductSession =>
                lSpectrumVerdict = LSpectrumExportEntry(
                    lConductSession,
                    lSpectrumKeyUnit,
                    lSpectrumKeyLength,
                    lSpectrumTargetUnit,
                    lSpectrumTargetLength,
                    GCHandle<LProseSlot>.ToIntPtr(lProsePin),
                    &LProseEntrance.LProseAccept));
        }
        return new LSpectrumReply(lSpectrumVerdict, lProseSlot.LProseValue);
    }

    public LSpectrumReply LSpectrumRemoveRun(string lSpectrumKey)
    {
        LProseSlot lProseSlot = new();
        LSpectrumVerdict lSpectrumVerdict = default;
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        fixed (char* lSpectrumKeyPointer = lSpectrumKey)
        {
            char* lSpectrumKeyUnit = lSpectrumKeyPointer;
            nuint lSpectrumKeyLength = nuint.CreateChecked(lSpectrumKey.Length);
            lConductEntrance.LConductEntranceRun(lConductSession =>
                lSpectrumVerdict = LSpectrumRemoveEntry(
                    lConductSession,
                    lSpectrumKeyUnit,
                    lSpectrumKeyLength,
                    GCHandle<LProseSlot>.ToIntPtr(lProsePin),
                    &LProseEntrance.LProseAccept));
        }
        return new LSpectrumReply(lSpectrumVerdict, lProseSlot.LProseValue);
    }

    internal static string LSpectrumStringRead(LProseItem lSpectrumItem) =>
        LProseEntrance.LProseRead(lSpectrumItem);

    internal static string[] LSpectrumArrayRead(LProseItem* lSpectrumPointer, nuint lSpectrumCount) =>
        LProseEntrance.LProseArrayRead(lSpectrumPointer, lSpectrumCount);

    internal static LSpectrumEntry[] LSpectrumEntriesRead(
        LSpectrumEntryItem* lSpectrumPointer,
        nuint lSpectrumCount,
        delegate*<LSpectrumEntryItem, LSpectrumEntry> lSpectrumReader) =>
        LProseEntrance.LProseArrayRead(lSpectrumPointer, lSpectrumCount, lSpectrumReader);
}
