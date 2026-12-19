#nullable enable

using System;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LDiaryEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, ulong, nuint, nint,
        delegate* unmanaged<nint, LDiaryBatchItem*, void>, void> LDiaryEntriesEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LDiaryFilesItem*, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LDiaryVerdict> LDiaryFilesEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        nint, delegate* unmanaged<nint, byte*, nuint, void>, LDiaryVerdict> LDiaryFileEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, void>
        LDiaryFolderEntry;
    private readonly delegate* unmanaged<void*, byte> LDiaryReadEntry;
    private readonly delegate* unmanaged<void*, byte, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        LDiaryVerdict> LDiarySetEntry;

    private LDiaryEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LDiaryEntriesEntry = (delegate* unmanaged<
            void*, ulong, nuint, nint, delegate* unmanaged<nint, LDiaryBatchItem*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "diary_entries_read");
        LDiaryFilesEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, LDiaryFilesItem*, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LDiaryVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diary_files_read");
        LDiaryFileEntry = (delegate* unmanaged<
            void*, char*, nuint, nint, delegate* unmanaged<nint, byte*, nuint, void>,
            nint, delegate* unmanaged<nint, byte*, nuint, void>, LDiaryVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diary_file_read");
        LDiaryFolderEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "diary_folder_read");
        LDiaryReadEntry = (delegate* unmanaged<void*, byte>)
            NativeLibrary.GetExport(lConductLibrary, "diary_verbosity_read");
        LDiarySetEntry = (delegate* unmanaged<
            void*, byte, nint, delegate* unmanaged<nint, byte*, nuint, void>, LDiaryVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diary_verbosity_set");
    }

    public static LDiaryEntrance LDiaryEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public LDiaryRow[] LDiaryEntriesRead(ulong lDiarySequence, nuint lDiaryLimit)
    {
        LConductBox<LDiaryRow[]> lDiarySlot = new() { lConductValue = [] };
        using GCHandle<LConductBox<LDiaryRow[]>> lDiaryHolder = new(lDiarySlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LDiaryEntriesEntry(
                lConductSession,
                lDiarySequence,
                lDiaryLimit,
                GCHandle<LConductBox<LDiaryRow[]>>.ToIntPtr(lDiaryHolder),
                &LDiaryEntriesAccept));
        return lDiarySlot.lConductValue!;
    }

    public LDiaryFilesReply LDiaryFilesRead()
    {
        LConductBox<LDiaryFile[]> lDiaryFilesSlot = new() { lConductValue = [] };
        LProseSlot lDiaryDetailSlot = new();
        LDiaryVerdict lDiaryVerdict = default;
        using GCHandle<LConductBox<LDiaryFile[]>> lDiaryFilesHolder = new(lDiaryFilesSlot);
        using GCHandle<LProseSlot> lDiaryDetailHolder = new(lDiaryDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lDiaryVerdict = LDiaryFilesEntry(
                lConductSession,
                GCHandle<LConductBox<LDiaryFile[]>>.ToIntPtr(lDiaryFilesHolder),
                &LDiaryFilesAccept,
                GCHandle<LProseSlot>.ToIntPtr(lDiaryDetailHolder),
                &LProseEntrance.LProseAccept));
        return new LDiaryFilesReply(lDiaryVerdict, lDiaryFilesSlot.lConductValue!, lDiaryDetailSlot.LProseValue);
    }

    public LDiaryContentReply LDiaryFileRead(string lDiaryPath)
    {
        LProseSlot lDiaryContentSlot = new();
        LProseSlot lDiaryDetailSlot = new();
        LDiaryVerdict lDiaryVerdict = default;
        using GCHandle<LProseSlot> lDiaryContentHolder = new(lDiaryContentSlot);
        using GCHandle<LProseSlot> lDiaryDetailHolder = new(lDiaryDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (char* lDiaryBuffer = lDiaryPath)
            {
                lDiaryVerdict = LDiaryFileEntry(
                    lConductSession,
                    lDiaryBuffer,
                    nuint.CreateChecked(lDiaryPath.Length),
                    GCHandle<LProseSlot>.ToIntPtr(lDiaryContentHolder),
                    &LProseEntrance.LProseAccept,
                    GCHandle<LProseSlot>.ToIntPtr(lDiaryDetailHolder),
                    &LProseEntrance.LProseAccept);
            }
        });
        return new LDiaryContentReply(lDiaryVerdict, lDiaryContentSlot.LProseValue, lDiaryDetailSlot.LProseValue);
    }

    public string LDiaryFolderRead()
    {
        LProseSlot lDiaryFolderSlot = new();
        using GCHandle<LProseSlot> lDiaryFolderHolder = new(lDiaryFolderSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LDiaryFolderEntry(
                lConductSession,
                GCHandle<LProseSlot>.ToIntPtr(lDiaryFolderHolder),
                &LProseEntrance.LProseAccept));
        return lDiaryFolderSlot.LProseValue;
    }

    public bool LDiaryVerbosityRead()
    {
        byte lDiaryFlag = 0;
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lDiaryFlag = LDiaryReadEntry(lConductSession));
        return lDiaryFlag != 0;
    }

    public LDiaryVerbosityReply LDiaryVerbositySet(bool lDiaryVerboseFlag)
    {
        LProseSlot lDiaryDetailSlot = new();
        LDiaryVerdict lDiaryVerdict = default;
        using GCHandle<LProseSlot> lDiaryDetailHolder = new(lDiaryDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lDiaryVerdict = LDiarySetEntry(
                lConductSession,
                lDiaryVerboseFlag ? (byte)1 : (byte)0,
                GCHandle<LProseSlot>.ToIntPtr(lDiaryDetailHolder),
                &LProseEntrance.LProseAccept));
        return new LDiaryVerbosityReply(lDiaryVerdict, lDiaryDetailSlot.LProseValue);
    }

    [UnmanagedCallersOnly]
    private static void LDiaryEntriesAccept(nint lDiaryContext, LDiaryBatchItem* lDiaryBatch)
    {
        int lDiaryTotal = int.CreateChecked(lDiaryBatch->lDiaryRowCount);
        LDiaryRow[] lDiaryRows = new LDiaryRow[lDiaryTotal];
        LDiaryRowItem* lDiaryItem = lDiaryBatch->lDiaryRowPointer;
        foreach (ref LDiaryRow lDiaryResult in lDiaryRows.AsSpan())
        {
            string lDiarySummary = LProseEntrance.LProseRead(lDiaryItem->lDiaryRowSummary);
            string? lDiaryDetail = lDiaryItem->lDiaryDetailFlag != 0
                ? LProseEntrance.LProseRead(lDiaryItem->lDiaryRowDetail)
                : null;
            double? lDiarySpan = lDiaryItem->lDiarySpanFlag != 0 ? lDiaryItem->lDiaryRowSpan : null;
            LDiaryExit? lDiaryExit = LDiaryExitRead(in lDiaryItem->lDiaryRowExit);
            lDiaryResult = new LDiaryRow(
                lDiaryItem->lDiaryRowSequence,
                lDiaryItem->lDiaryRowTime,
                lDiaryItem->lDiaryRowKind,
                lDiarySummary,
                lDiaryDetail,
                lDiarySpan,
                lDiaryExit);
            lDiaryItem++;
        }
        GCHandle<LConductBox<LDiaryRow[]>>.FromIntPtr(lDiaryContext).Target.lConductValue = lDiaryRows;
    }

    private static LDiaryExit? LDiaryExitRead(in LDiaryExitItem lDiaryItem) =>
        lDiaryItem.lDiaryExitPresence != 0
            ? new(
                lDiaryItem.lDiaryExitCode,
                LProseEntrance.LProseRead(lDiaryItem.lDiaryExitKey),
                lDiaryItem.lDiarySymbolPresence != 0
                    ? LProseEntrance.LProseRead(lDiaryItem.lDiaryExitSymbol)
                    : null,
                lDiaryItem.lDiaryExitVisibility != 0)
            : null;

    [UnmanagedCallersOnly]
    private static void LDiaryFilesAccept(nint lDiaryContext, LDiaryFilesItem* lDiaryFiles)
    {
        int lDiaryTotal = int.CreateChecked(lDiaryFiles->lDiaryFileCount);
        LDiaryFile[] lDiaryList = new LDiaryFile[lDiaryTotal];
        LDiaryFileItem* lDiaryItem = lDiaryFiles->lDiaryFilePointer;
        foreach (ref LDiaryFile lDiaryResult in lDiaryList.AsSpan())
        {
            lDiaryResult = new LDiaryFile(
                LProseEntrance.LProseRead(lDiaryItem->lDiaryFileName),
                LProseEntrance.LProseRead(lDiaryItem->lDiaryFilePath));
            lDiaryItem++;
        }
        GCHandle<LConductBox<LDiaryFile[]>>.FromIntPtr(lDiaryContext).Target.lConductValue = lDiaryList;
    }
}
