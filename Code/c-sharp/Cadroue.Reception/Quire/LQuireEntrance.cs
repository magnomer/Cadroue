#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LQuireEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LQuireKind, byte*, LQuireVerdict> LQuireAdditionEntry;
    private readonly delegate* unmanaged<void*, byte> LQuireClearEntry;
    private readonly delegate* unmanaged<void*, byte*, byte, LQuireVerdict> LQuireClosureEntry;
    private readonly delegate* unmanaged<void*, byte*, int, LQuireVerdict> LQuireMoveEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, LQuireVerdict> LQuireNameEntry;
    private readonly delegate* unmanaged<void*, byte*, LQuireVerdict> LQuireSelectionEntry;
    private readonly delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LQuireTitleItem*, nuint, void>, void>
        LQuireTitleEntry;

    private LQuireEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LQuireAdditionEntry = (delegate* unmanaged<void*, LQuireKind, byte*, LQuireVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "quire_entrance_add");
        LQuireClearEntry = (delegate* unmanaged<void*, byte>)
            NativeLibrary.GetExport(lConductLibrary, "quire_entrance_clear");
        LQuireClosureEntry = (delegate* unmanaged<void*, byte*, byte, LQuireVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "quire_entrance_close");
        LQuireMoveEntry = (delegate* unmanaged<void*, byte*, int, LQuireVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "quire_entrance_move");
        LQuireNameEntry = (delegate* unmanaged<void*, byte*, char*, nuint, LQuireVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "quire_name_change");
        LQuireSelectionEntry = (delegate* unmanaged<void*, byte*, LQuireVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "quire_entrance_select");
        LQuireTitleEntry = (delegate* unmanaged<void*, nint, delegate* unmanaged<nint, LQuireTitleItem*, nuint, void>,
            void>)
            NativeLibrary.GetExport(lConductLibrary, "quire_titles_read");
    }

    public static LQuireEntrance LQuireEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    public LQuireTitle[] LQuireTitlesRead()
    {
        LConductBox<LQuireTitle[]> lQuireSlot = new() { lConductValue = [] };
        using GCHandle<LConductBox<LQuireTitle[]>> lQuireHolder = new(lQuireSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LQuireTitleEntry(
                lConductSession,
                GCHandle<LConductBox<LQuireTitle[]>>.ToIntPtr(lQuireHolder),
                &LQuireTitleAccept));
        return lQuireSlot.lConductValue!;
    }

    public LQuireVerdict LQuireEntranceSelect(Guid lQuireTab) =>
        lConductEntrance.LConductTabRun(lQuireTab, (lConductSession, lIdentityBytes) =>
            LQuireSelectionEntry(lConductSession, lIdentityBytes));

    public LQuireVerdict LQuireEntranceClose(Guid lQuireTab, bool lQuireConfirmation) =>
        lConductEntrance.LConductTabRun(lQuireTab, (lConductSession, lIdentityBytes) =>
            LQuireClosureEntry(
                lConductSession,
                lIdentityBytes,
                Unsafe.BitCast<bool, byte>(lQuireConfirmation)));

    public LQuireVerdict LQuireNameChange(Guid lQuireTab, string lQuireName) =>
        lConductEntrance.LConductTabRun(lQuireTab, (lConductSession, lIdentityBytes) =>
        {
            fixed (char* lQuireBuffer = lQuireName)
            {
                return LQuireNameEntry(
                    lConductSession,
                    lIdentityBytes,
                    lQuireBuffer,
                    nuint.CreateChecked(lQuireName.Length));
            }
        });

    public LQuireVerdict LQuireEntranceMove(Guid lQuireTab, int lQuireIndex) =>
        lConductEntrance.LConductTabRun(lQuireTab, (lConductSession, lIdentityBytes) =>
            LQuireMoveEntry(lConductSession, lIdentityBytes, lQuireIndex));

    public bool LQuireEntranceClear()
    {
        byte lQuireResult = default;
        lConductEntrance.LConductEntranceRun(
            lConductSession => lQuireResult = LQuireClearEntry(lConductSession));
        return Unsafe.BitCast<byte, bool>(lQuireResult);
    }

    [UnmanagedCallersOnly]
    private static void LQuireTitleAccept(
        nint lQuireContext,
        LQuireTitleItem* lQuireItems,
        nuint lQuireCount) =>
        GCHandle<LConductBox<LQuireTitle[]>>.FromIntPtr(lQuireContext).Target.lConductValue =
            LProseEntrance.LProseArrayRead<LQuireTitleItem, LQuireTitle>(lQuireItems, lQuireCount, &LQuireTitleRead);

    private static LQuireTitle LQuireTitleRead(LQuireTitleItem lQuireItem) =>
        new(
            LIdentityEntrance.LIdentityRead(lQuireItem.lQuireIdentity),
            lQuireItem.lQuireKind,
            lQuireItem.lQuireNamePresence != 0,
            LProseEntrance.LProseRead(lQuireItem.lQuireNameByte, lQuireItem.lQuireNameLength),
            lQuireItem.lQuireOrdinalPresence != 0,
            lQuireItem.lQuireOrdinal,
            lQuireItem.lQuireSelection != 0);

    public LQuireResult LQuireEntranceAdd(LQuireKind lQuireKind)
    {
        LQuireResult lQuireResult = default;
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            LIdentityBlock lQuireIdentity = default;
            LQuireVerdict lQuireVerdict = LQuireAdditionEntry(
                lConductSession, lQuireKind, (byte*)&lQuireIdentity);
            lQuireResult = new(lQuireVerdict, LIdentityEntrance.LIdentityRead(lQuireIdentity));
        });
        return lQuireResult;
    }
}
