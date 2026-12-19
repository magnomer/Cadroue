#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LSortieEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, byte, nuint*, LSortieVerdict> LSortieAutomationEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LSortiePreviewItem*, void>, void>
        LSortiePreviewEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LSortieFaceItem*, void>,
        LSortieVerdict> LSortieReadEntry;
    private readonly delegate* unmanaged<void*, ulong, ulong, nint,
        delegate* unmanaged<nint, LSortieReceiptItem*, void>, LSortieResult> LSortieReceiptEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, LSortieGesture, nuint*, LSortieResult>
        LSortieStartEntry;
    private readonly delegate* unmanaged<void*, byte*, LSortieTargetKind, byte*, nuint*, LSortieVerdict>
        LSortieTargetEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, LSortieAdmissionItem*, LSortieResult>
        LSortieTotalityEntry;

    private LSortieEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LSortieAutomationEntry = (delegate* unmanaged<void*, byte*, byte, nuint*, LSortieVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "sortie_automation_set");
        LSortiePreviewEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint,
            LSortiePreviewItem*,
            void>, void>)
            NativeLibrary.GetExport(lConductLibrary, "sortie_preview_read");
        LSortieReadEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LSortieFaceItem*,
            void>,
            LSortieVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "sortie_read");
        LSortieReceiptEntry = (delegate* unmanaged<void*, ulong, ulong, nint, delegate* unmanaged<nint,
            LSortieReceiptItem*, void>, LSortieResult>)
            NativeLibrary.GetExport(lConductLibrary, "sortie_receipt_read");
        LSortieStartEntry = (delegate* unmanaged<void*, byte*, char*, nuint, LSortieGesture, nuint*, LSortieResult>)
            NativeLibrary.GetExport(lConductLibrary, "sortie_start");
        LSortieTargetEntry = (delegate* unmanaged<void*, byte*, LSortieTargetKind, byte*, nuint*, LSortieVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "sortie_target_select");
        LSortieTotalityEntry = (delegate* unmanaged<void*, byte*, char*, nuint, LSortieAdmissionItem*,
            LSortieResult>)
            NativeLibrary.GetExport(lConductLibrary, "sortie_totality_start");
    }

    public static LSortieEntrance LSortieEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private sealed class LSortieFaceSlot
    {
        public LSortieTargetKind LSortieTargetKind { get; set; }
        public Guid LSortieTargetTab { get; set; }
        public bool LSortieAutomation { get; set; }
        public bool LSortieVisibility { get; set; }
        public bool LSortieAutoVisibility { get; set; }
        public LSortieOption[] LSortieOptionList { get; set; } = [];
    }

    public LSortieFace LSortieEntranceRead(Guid lSortieTab)
    {
        LSortieFaceSlot lSortieSlot = new();
        using GCHandle<LSortieFaceSlot> lSortieHolder = new(lSortieSlot);
        LSortieVerdict lSortieVerdict = lConductEntrance.LConductTabRun(lSortieTab,
            (lConductSession, lSortieTabBytes) => LSortieReadEntry(
                lConductSession, lSortieTabBytes,
                GCHandle<LSortieFaceSlot>.ToIntPtr(lSortieHolder), &LSortieFaceAccept));
        return new LSortieFace(
            lSortieVerdict,
            lSortieSlot.LSortieTargetKind,
            lSortieSlot.LSortieTargetTab,
            lSortieSlot.LSortieAutomation,
            lSortieSlot.LSortieVisibility,
            lSortieSlot.LSortieAutoVisibility,
            lSortieSlot.LSortieOptionList);
    }

    public LSortiePreview LSortiePreviewRead(Guid lSortieTab)
    {
        LConductBox<LSortiePreview> lSortieSlot = new();
        using GCHandle<LConductBox<LSortiePreview>> lSortieHolder = new(lSortieSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LIdentityEntrance.LIdentityRun(lSortieTab, lSortieTabBytes =>
                LSortiePreviewEntry(lConductSession, lSortieTabBytes,
                    GCHandle<LConductBox<LSortiePreview>>.ToIntPtr(lSortieHolder), &LSortiePreviewAccept)));
        return lSortieSlot.lConductValue;
    }

    [UnmanagedCallersOnly]
    private static void LSortiePreviewAccept(nint lSortieContext, LSortiePreviewItem* lSortiePreview) =>
        GCHandle<LConductBox<LSortiePreview>>.FromIntPtr(lSortieContext).Target.lConductValue = new(
            LProseEntrance.LProseRead(lSortiePreview->lSortiePicture),
            LProseEntrance.LProseRead(lSortiePreview->lSortieSound));

    public LSortieVerdict LSortieTargetSelect(
        Guid lSortieTab,
        LSortieTargetKind lSortieKind,
        Guid lSortieDestination,
        out nuint lSortieCount)
    {
        var lSortieReply = lConductEntrance.LConductTabRun(lSortieTab, (lConductSession, lSortieTabBytes) =>
            LIdentityEntrance.LIdentityRun(lSortieDestination, lSortieTargetBytes =>
            {
                nuint lSortieOutput = 0;
                LSortieVerdict lSortieVerdict = LSortieTargetEntry(
                    lConductSession,
                    lSortieTabBytes,
                    lSortieKind,
                    lSortieTargetBytes,
                    &lSortieOutput);
                return (lSortieVerdict, lSortieOutput);
            }));
        lSortieCount = lSortieReply.lSortieOutput;
        return lSortieReply.lSortieVerdict;
    }

    public LSortieVerdict LSortieAutomationSet(
        Guid lSortieTab,
        bool lSortieAutomation,
        out nuint lSortieCount)
    {
        var lSortieReply = lConductEntrance.LConductTabRun(lSortieTab, (lConductSession, lSortieTabBytes) =>
        {
            nuint lSortieOutput = 0;
            LSortieVerdict lSortieVerdict = LSortieAutomationEntry(
                lConductSession,
                lSortieTabBytes,
                Unsafe.BitCast<bool, byte>(lSortieAutomation),
                &lSortieOutput);
            return (lSortieVerdict, lSortieOutput);
        });
        lSortieCount = lSortieReply.lSortieOutput;
        return lSortieReply.lSortieVerdict;
    }

    [UnmanagedCallersOnly]
    private static void LSortieFaceAccept(
        nint lSortieContext,
        LSortieFaceItem* lSortieFace)
    {
        LSortieFaceSlot lSortieSlot = GCHandle<LSortieFaceSlot>.FromIntPtr(lSortieContext).Target;
        lSortieSlot.LSortieTargetKind = lSortieFace->lSortieTargetKind;
        lSortieSlot.LSortieTargetTab = LIdentityEntrance.LIdentityRead(lSortieFace->lSortieTargetTab);
        lSortieSlot.LSortieAutomation = lSortieFace->lSortieAutomation != 0;
        lSortieSlot.LSortieVisibility = lSortieFace->lSortieVisibility != 0;
        lSortieSlot.LSortieAutoVisibility = lSortieFace->lSortieAutoVisibility != 0;
        lSortieSlot.LSortieOptionList = LProseEntrance.LProseArrayRead<LSortieOptionItem, LSortieOption>(
            lSortieFace->lSortieOptionPointer, lSortieFace->lSortieOptionCount, &LSortieOptionRead);
    }

    private static LSortieOption LSortieOptionRead(LSortieOptionItem lSortieOption) =>
        new(lSortieOption.lSortieTargetKind, LIdentityEntrance.LIdentityRead(lSortieOption.lSortieTargetTab),
            lSortieOption.lSortieKindPresence != 0, lSortieOption.lSortieKind,
            lSortieOption.lSortieOrdinalPresence != 0, lSortieOption.lSortieOrdinal,
            lSortieOption.lSortieNamePresence != 0,
            LProseEntrance.LProseRead(lSortieOption.lSortieNameByte, lSortieOption.lSortieNameLength));

    public LSortieResult LSortieEntranceStart(
        Guid lSortieTab, string lSortieTitle, LSortieGesture lSortieGesture,
        out nuint lSortieCount)
    {
        var lSortieReply = lConductEntrance.LConductTabRun(lSortieTab, (lConductSession, lSortieTabBytes) =>
        {
            fixed (char* lSortieTitleUnit = lSortieTitle)
            {
                nuint lSortieOutput = 0;
                LSortieResult lSortieResult = LSortieStartEntry(
                    lConductSession, lSortieTabBytes, lSortieTitleUnit,
                    nuint.CreateChecked(lSortieTitle.Length),
                    lSortieGesture, &lSortieOutput);
                return (lSortieResult, lSortieOutput);
            }
        });
        lSortieCount = lSortieReply.lSortieOutput;
        return lSortieReply.lSortieResult;
    }

    public LSortieAdmission LSortieTotalityStart(Guid lSortieTab, string lSortieTitle)
    {
        return lConductEntrance.LConductTabRun(lSortieTab, (lConductSession, lSortieTabBytes) =>
        {
            fixed (char* lSortieTitleUnit = lSortieTitle)
            {
                LSortieAdmissionItem lSortieOutput = default;
                LSortieResult lSortieResult = LSortieTotalityEntry(
                    lConductSession, lSortieTabBytes, lSortieTitleUnit,
                    nuint.CreateChecked(lSortieTitle.Length), &lSortieOutput);
                return new LSortieAdmission(lSortieResult, lSortieOutput.lSortieSerial);
            }
        });
    }

    public LSortieResult LSortieReceiptRead(
        ulong lSortieSerial, ulong lSortiePage, out LSortieReceipt? lSortieReceipt)
    {
        LConductBox<LSortieReceipt> lSortieSlot = new();
        using GCHandle<LConductBox<LSortieReceipt>> lSortieHolder = new(lSortieSlot);
        LSortieResult lSortieResult = default;
        lConductEntrance.LConductEntranceRun(lConductSession =>
            lSortieResult = LSortieReceiptEntry(
                lConductSession, lSortieSerial, lSortiePage,
                GCHandle<LConductBox<LSortieReceipt>>.ToIntPtr(lSortieHolder), &LSortieReceiptAccept));
        lSortieReceipt = lSortieSlot.lConductValue;
        return lSortieResult;
    }

    [UnmanagedCallersOnly]
    private static void LSortieReceiptAccept(nint lSortieContext, LSortieReceiptItem* lSortieItem)
    {
        GCHandle<LConductBox<LSortieReceipt>>.FromIntPtr(lSortieContext).Target.lConductValue = new(
            lSortieItem->lSortieKind, lSortieItem->lSortieSerial,
            LIdentityEntrance.LIdentityRead(lSortieItem->lSortieTab),
            lSortieItem->lSortiePendingSerial, LIdentityEntrance.LIdentityRead(lSortieItem->lSortiePendingTab),
            lSortieItem->lSortieJobs, lSortieItem->lSortieOmission, lSortieItem->lSortieRefusal,
            lSortieItem->lSortieUncertainty, lSortieItem->lSortieTotal, lSortieItem->lSortieEnding,
            lSortieItem->lSortieGesture, lSortieItem->lSortieReason,
            lSortieItem->lSortiePathPresence != 0,
            LProseEntrance.LProseRead(lSortieItem->lSortiePath),
            lSortieItem->lSortiePageCount,
            LProseEntrance.LProseArrayRead<LSortieRowItem, LSortieRow>(
                lSortieItem->lSortieRowPointer, lSortieItem->lSortieRowCount, &LSortieRowRead));
    }

    private static LSortieRow LSortieRowRead(LSortieRowItem lSortieRow) =>
        new(lSortieRow.lSortieOrdinal, LProseEntrance.LProseRead(lSortieRow.lSortiePath),
            LProseEntrance.LProseRead(lSortieRow.lSortieGroup),
            lSortieRow.lSortieJobs, lSortieRow.lSortieStatus, lSortieRow.lSortieSkip, lSortieRow.lSortieReason);
}
