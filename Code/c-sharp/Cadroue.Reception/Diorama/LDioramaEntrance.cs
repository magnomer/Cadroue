#nullable enable

using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LDioramaEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>
        LDioramaCatalogueEntry;
    private readonly delegate* unmanaged<void*, LDioramaLayoutItem*, nuint, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict> LDioramaRetentionEntry;
    private readonly delegate* unmanaged<void*, nint*, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        LDioramaVerdict> LDioramaStartupEntry;
    private readonly delegate* unmanaged<void*, LDioramaLayoutItem*, nuint, nint,
        delegate* unmanaged<nint, LDioramaViewItem*, void>, void> LDioramaViewEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        LDioramaVerdict> LDioramaDeleteEntry;
    private readonly delegate* unmanaged<void*, LDioramaLayoutItem*, nuint, char*, nuint, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict> LDioramaSaveEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, byte, nint*, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict> LDioramaPrepareEntry;
    private readonly delegate* unmanaged<void*, nint, nint, delegate* unmanaged<nint, LDioramaRestoreItem*, void>, void>
        LDioramaApplyEntry;
    private readonly delegate* unmanaged<nint, void> LDioramaReleaseEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, char*, nuint, char*, nuint, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict> LDioramaExportEntry, LDioramaImportEntry;

    private LDioramaEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LDioramaCatalogueEntry = (delegate* unmanaged<
            void*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_catalogue_load");
        LDioramaRetentionEntry = (delegate* unmanaged<
            void*, LDioramaLayoutItem*, nuint, nint, delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_startup_save");
        LDioramaStartupEntry = (delegate* unmanaged<
            void*, nint*, nint, delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_startup_prepare");
        LDioramaViewEntry = (delegate* unmanaged<
            void*, LDioramaLayoutItem*, nuint, nint, delegate* unmanaged<nint, LDioramaViewItem*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_view_read");
        LDioramaSaveEntry = (delegate* unmanaged<
            void*, LDioramaLayoutItem*, nuint, char*, nuint, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_scene_save");
        LDioramaPrepareEntry = (delegate* unmanaged<
            void*, char*, nuint, byte, nint*, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_load_prepare");
        LDioramaApplyEntry = (delegate* unmanaged<
            void*, nint, nint, delegate* unmanaged<nint, LDioramaRestoreItem*, void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_load_apply");
        LDioramaReleaseEntry = (delegate* unmanaged<nint, void>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_ticket_release");
        LDioramaDeleteEntry = (delegate* unmanaged<
            void*, char*, nuint, nint, delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_scene_delete");
        LDioramaExportEntry = (delegate* unmanaged<
            void*, char*, nuint, char*, nuint, char*, nuint, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_file_export");
        LDioramaImportEntry = (delegate* unmanaged<
            void*, char*, nuint, char*, nuint, char*, nuint, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, LDioramaVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "diorama_file_import");
    }

    public static LDioramaEntrance LDioramaEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public LDioramaPrepareReply LDioramaStartupPrepare()
    {
        LProseSlot lProseDetailSlot = new();
        LDioramaVerdict lDioramaVerdict = default;
        nint lDioramaPointer = 0;
        using GCHandle<LProseSlot> lProseDetailPin = new(lProseDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            nint lDioramaTicketPointer = 0;
            lDioramaVerdict = LDioramaStartupEntry(
                lConductSession, &lDioramaTicketPointer,
                GCHandle<LProseSlot>.ToIntPtr(lProseDetailPin), &LProseEntrance.LProseAccept);
            lDioramaPointer = lDioramaTicketPointer;
        });
        return new LDioramaPrepareReply(
            lDioramaVerdict, new LDioramaTicket(lDioramaPointer), lProseDetailSlot.LProseValue);
    }

    public LDioramaReply LDioramaCatalogueLoad() =>
        LDioramaReplyRun((lConductSession, lDioramaDetail) =>
            LDioramaCatalogueEntry(lConductSession, lDioramaDetail, &LProseEntrance.LProseAccept));

    public LDioramaReply LDioramaStartupSave(LDioramaLayout[] lDioramaLayoutList) =>
        LDioramaReplyRun((lConductSession, lDioramaDetail) =>
            LDioramaLayoutRun(lDioramaLayoutList, (lDioramaPointer, lDioramaLength) =>
                LDioramaRetentionEntry(
                    lConductSession, lDioramaPointer, lDioramaLength, lDioramaDetail, &LProseEntrance.LProseAccept)));

    public LDioramaView LDioramaViewRead(LDioramaLayout[] lDioramaLayoutList)
    {
        LConductBox<LDioramaView> lDioramaViewSlot = new();
        using GCHandle<LConductBox<LDioramaView>> lDioramaViewPin = new(lDioramaViewSlot);
        return LDioramaLayoutRun(lDioramaLayoutList, (lDioramaPointer, lDioramaLength) =>
        {
            lConductEntrance.LConductEntranceRun(lConductSession =>
                LDioramaViewEntry(
                    lConductSession, lDioramaPointer, lDioramaLength,
                    GCHandle<LConductBox<LDioramaView>>.ToIntPtr(lDioramaViewPin),
                    &LDioramaViewAccept));
            return lDioramaViewSlot.lConductValue;
        });
    }

    public LDioramaReply LDioramaSceneSave(string lDioramaName, LDioramaLayout[] lDioramaLayoutList) =>
        LDioramaReplyRun((lConductSession, lDioramaDetail) =>
            LDioramaLayoutRun(lDioramaLayoutList, (lDioramaPointer, lDioramaLength) =>
            {
                fixed (char* lDioramaNamePointer = lDioramaName)
                {
                    return LDioramaSaveEntry(
                        lConductSession, lDioramaPointer, lDioramaLength, lDioramaNamePointer,
                        nuint.CreateChecked(lDioramaName.Length), lDioramaDetail, &LProseEntrance.LProseAccept);
                }
            }));

    private delegate Value LDioramaLayoutAction<Value>(LDioramaLayoutItem* lDioramaPointer, nuint lDioramaLength);

    private static Value LDioramaLayoutRun<Value>(
        LDioramaLayout[] lDioramaLayoutList, LDioramaLayoutAction<Value> lDioramaLayoutAction)
    {
        List<LDioramaLayoutItem> lDioramaBuffer = new(lDioramaLayoutList.Length);
        fixed (double* lDioramaWidth = lDioramaLayoutList.SelectMany(lDioramaItem =>
            lDioramaItem.LDioramaPanelWidth).ToArray())
        fixed (nuint* lDioramaFold = lDioramaLayoutList.SelectMany(lDioramaItem =>
            lDioramaItem.LDioramaPanelFold).ToArray())
        {
            int lDioramaWidthOffset = 0, lDioramaFoldOffset = 0;
            foreach (var lDioramaLayout in lDioramaLayoutList)
            {
                LDioramaLayoutItem lDioramaItem = new()
                {
                    lDioramaWidthPointer = lDioramaWidth + lDioramaWidthOffset,
                    lDioramaWidthCount = nuint.CreateChecked(lDioramaLayout.LDioramaPanelWidth.Length),
                    lDioramaFoldPointer = lDioramaFold + lDioramaFoldOffset,
                    lDioramaFoldCount = nuint.CreateChecked(lDioramaLayout.LDioramaPanelFold.Length),
                    lDioramaExportHiding = Unsafe.BitCast<bool, byte>(lDioramaLayout.LDioramaExportHiding)
                };
                LIdentityEntrance.LIdentityWrite(lDioramaLayout.LDioramaIdentity, lDioramaItem.lDioramaIdentity);
                lDioramaBuffer.Add(lDioramaItem);
                lDioramaWidthOffset += lDioramaLayout.LDioramaPanelWidth.Length;
                lDioramaFoldOffset += lDioramaLayout.LDioramaPanelFold.Length;
            }
            fixed (LDioramaLayoutItem* lDioramaPointer = CollectionsMarshal.AsSpan(lDioramaBuffer))
                return lDioramaLayoutAction(lDioramaPointer, nuint.CreateChecked(lDioramaBuffer.Count));
        }
    }

    public LDioramaPrepareReply LDioramaLoadPrepare(string lDioramaName, bool lDioramaOccupancy)
    {
        LProseSlot lProseDetailSlot = new();
        LDioramaVerdict lDioramaVerdict = default;
        nint lDioramaPointer = 0;
        using GCHandle<LProseSlot> lProseDetailPin = new(lProseDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (char* lDioramaNamePointer = lDioramaName)
            {
                nint lDioramaTicketPointer = 0;
                lDioramaVerdict = LDioramaPrepareEntry(
                    lConductSession,
                    lDioramaNamePointer,
                    nuint.CreateChecked(lDioramaName.Length),
                    Unsafe.BitCast<bool, byte>(lDioramaOccupancy),
                    &lDioramaTicketPointer,
                    GCHandle<LProseSlot>.ToIntPtr(lProseDetailPin),
                    &LProseEntrance.LProseAccept);
                lDioramaPointer = lDioramaTicketPointer;
            }
        });
        return new LDioramaPrepareReply(
            lDioramaVerdict, new LDioramaTicket(lDioramaPointer), lProseDetailSlot.LProseValue);
    }

    public LDioramaRestoreReply LDioramaLoadApply(LDioramaTicket lDioramaTicket)
    {
        LConductBox<LDioramaRestoreReply> lDioramaRestoreSlot = new();
        using GCHandle<LConductBox<LDioramaRestoreReply>> lDioramaRestorePin = new(lDioramaRestoreSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LDioramaApplyEntry(
                lConductSession,
                lDioramaTicket.LDioramaPointer,
                GCHandle<LConductBox<LDioramaRestoreReply>>.ToIntPtr(lDioramaRestorePin),
                &LDioramaRestoreAccept));
        return lDioramaRestoreSlot.lConductValue;
    }

    public void LDioramaTicketRelease(LDioramaTicket lDioramaTicket) =>
        LDioramaReleaseEntry(lDioramaTicket.LDioramaPointer);

    public LDioramaReply LDioramaSceneDelete(string lDioramaName)
    {
        LProseSlot lProseDetailSlot = new();
        LDioramaVerdict lDioramaVerdict = default;
        using GCHandle<LProseSlot> lProseDetailPin = new(lProseDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (char* lDioramaNamePointer = lDioramaName)
            {
                lDioramaVerdict = LDioramaDeleteEntry(
                    lConductSession,
                    lDioramaNamePointer,
                    nuint.CreateChecked(lDioramaName.Length),
                    GCHandle<LProseSlot>.ToIntPtr(lProseDetailPin),
                    &LProseEntrance.LProseAccept);
            }
        });
        return new LDioramaReply(lDioramaVerdict, lProseDetailSlot.LProseValue);
    }

    public LDioramaReply LDioramaFileExport(
        string lDioramaName, string lDioramaFallback, string lDioramaPath)
    {
        LProseSlot lProseDetailSlot = new();
        LDioramaVerdict lDioramaVerdict = default;
        using GCHandle<LProseSlot> lProseDetailPin = new(lProseDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (char* lDioramaNamePointer = lDioramaName)
            fixed (char* lDioramaFallbackPointer = lDioramaFallback)
            fixed (char* lDioramaPathPointer = lDioramaPath)
            {
                lDioramaVerdict = LDioramaExportEntry(
                    lConductSession,
                    lDioramaNamePointer,
                    nuint.CreateChecked(lDioramaName.Length),
                    lDioramaFallbackPointer,
                    nuint.CreateChecked(lDioramaFallback.Length),
                    lDioramaPathPointer,
                    nuint.CreateChecked(lDioramaPath.Length),
                    GCHandle<LProseSlot>.ToIntPtr(lProseDetailPin),
                    &LProseEntrance.LProseAccept);
            }
        });
        return new LDioramaReply(lDioramaVerdict, lProseDetailSlot.LProseValue);
    }

    public LDioramaReply LDioramaFileImport(
        string lDioramaPath, string lDioramaStem, string lDioramaFallback) =>
        LDioramaReplyRun((lConductSession, lDioramaDetail) =>
        {
            fixed (char* lDioramaPathPointer = lDioramaPath)
            fixed (char* lDioramaStemPointer = lDioramaStem)
            fixed (char* lDioramaFallbackPointer = lDioramaFallback)
            {
                return LDioramaImportEntry(
                    lConductSession,
                    lDioramaPathPointer,
                    nuint.CreateChecked(lDioramaPath.Length),
                    lDioramaStemPointer,
                    nuint.CreateChecked(lDioramaStem.Length),
                    lDioramaFallbackPointer,
                    nuint.CreateChecked(lDioramaFallback.Length),
                    lDioramaDetail,
                    &LProseEntrance.LProseAccept);
            }
        });

    private delegate LDioramaVerdict LDioramaAction(void* lConductSession, nint lDioramaDetail);

    private LDioramaReply LDioramaReplyRun(LDioramaAction lDioramaAction)
    {
        LProseSlot lProseDetailSlot = new();
        LDioramaVerdict lDioramaVerdict = default;
        using GCHandle<LProseSlot> lProseDetailPin = new(lProseDetailSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lDioramaVerdict = lDioramaAction(lConductSession, GCHandle<LProseSlot>.ToIntPtr(lProseDetailPin)));
        return new LDioramaReply(lDioramaVerdict, lProseDetailSlot.LProseValue);
    }

    [UnmanagedCallersOnly]
    private static void LDioramaViewAccept(nint lDioramaContext, LDioramaViewItem* lDioramaItem)
    {
        LConductBox<LDioramaView> lDioramaViewSlot =
            GCHandle<LConductBox<LDioramaView>>.FromIntPtr(lDioramaContext).Target;
        lDioramaViewSlot.lConductValue = new LDioramaView(
            LProseEntrance.LProseArrayRead(lDioramaItem->lDioramaEntryPointer, lDioramaItem->lDioramaEntryCount),
            LProseEntrance.LProseRead(lDioramaItem->lDioramaActiveName),
            lDioramaItem->lDioramaDirtyFlag != 0);
    }

    [UnmanagedCallersOnly]
    private static void LDioramaRestoreAccept(
        nint lDioramaContext, LDioramaRestoreItem* lDioramaItem)
    {
        LConductBox<LDioramaRestoreReply> lDioramaRestoreSlot =
            GCHandle<LConductBox<LDioramaRestoreReply>>.FromIntPtr(lDioramaContext).Target;
        lDioramaRestoreSlot.lConductValue = new LDioramaRestoreReply(
            lDioramaItem->lDioramaRestoreAcceptance != 0,
            lDioramaItem->lDioramaRestorePresence != 0,
            LProseEntrance.LProseRead(lDioramaItem->lDioramaRestoreReason),
            LDioramaLayoutRead(lDioramaItem->lDioramaLayoutPointer, lDioramaItem->lDioramaLayoutCount));
    }

    private static LDioramaLayout[] LDioramaLayoutRead(LDioramaLayoutItem* lDioramaPointer, nuint lDioramaLength)
    {
        int lDioramaCount = int.CreateChecked(lDioramaLength);
        List<LDioramaLayout> lDioramaList = new(lDioramaCount);
        foreach (var lDioramaItem in new ReadOnlySpan<LDioramaLayoutItem>(lDioramaPointer, lDioramaCount))
            lDioramaList.Add(new LDioramaLayout(
                LIdentityEntrance.LIdentityRead(lDioramaItem.lDioramaIdentity),
                new ReadOnlySpan<double>(
                    lDioramaItem.lDioramaWidthPointer, int.CreateChecked(lDioramaItem.lDioramaWidthCount)).ToArray(),
                lDioramaItem.lDioramaExportHiding != 0,
                new ReadOnlySpan<nuint>(
                    lDioramaItem.lDioramaFoldPointer, int.CreateChecked(lDioramaItem.lDioramaFoldCount)).ToArray()));
        return lDioramaList.ToArray();
    }
}
