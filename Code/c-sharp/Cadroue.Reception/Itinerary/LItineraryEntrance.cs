#nullable enable
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LItineraryEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, byte*, byte> LItineraryReadEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, char*, nuint, char*, nuint, char*, nuint,
        byte> LItineraryCommitEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, byte*, nuint, void>,
        byte*, byte> LItineraryOrderEntry;
    private readonly delegate* unmanaged<void*, byte*, char*, nuint, int, char*, nuint, byte> LItineraryMoveEntry;

    private LItineraryEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LItineraryReadEntry = (delegate* unmanaged<void*, byte*, char*, nuint, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, byte*, byte>)NativeLibrary.GetExport(lConductLibrary,
                "itinerary_view_read");
        LItineraryCommitEntry = (delegate* unmanaged<void*, byte*, char*, nuint, char*, nuint, char*, nuint,
            char*, nuint, byte>)NativeLibrary.GetExport(lConductLibrary, "itinerary_stage_commit");
        LItineraryOrderEntry = (delegate* unmanaged<void*, byte*, nint,
            delegate* unmanaged<nint, byte*, nuint, void>, byte*, byte>)NativeLibrary.GetExport(lConductLibrary,
                "itinerary_order_read");
        LItineraryMoveEntry = (delegate* unmanaged<void*, byte*, char*, nuint, int, char*, nuint,
            byte>)NativeLibrary.GetExport(lConductLibrary, "itinerary_order_move");
    }

    public static LItineraryEntrance LItineraryEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    [UnmanagedCallersOnly]
    private static void LItineraryValueAccept(
        nint lItineraryContext, byte* lItineraryUnit, nuint lItineraryLength) =>
        GCHandle<List<string>>.FromIntPtr(lItineraryContext).Target.Add(
            LProseEntrance.LProseRead(lItineraryUnit, lItineraryLength));

    private delegate byte LItineraryReadAction(
        void* lConductSession, byte* lItineraryBuffer, nint lItineraryContext, byte* lItineraryOutput);

    public LItineraryView LItineraryStageRead(Guid lItineraryTab, string lItineraryStage) =>
        LItineraryViewRead(lItineraryTab, (lConductSession, lItineraryBuffer, lItineraryContext, lItineraryOutput) =>
        {
            fixed (char* lItineraryName = lItineraryStage)
                return LItineraryReadEntry(
                    lConductSession, lItineraryBuffer, lItineraryName, nuint.CreateChecked(lItineraryStage.Length),
                    lItineraryContext, &LItineraryValueAccept, lItineraryOutput);
        });

    public byte LItineraryStageUpdate(Guid lItineraryTab, string lItineraryStage,
        string lItineraryField, string lItineraryValue, string[] lItineraryFileList)
    {
        string lItineraryPath = string.Join('\0', lItineraryFileList);
        return lConductEntrance.LConductTabRun(lItineraryTab, (lConductSession, lItineraryBuffer) =>
        {
            fixed (char* lItineraryName = lItineraryStage)
            fixed (char* lItineraryKey = lItineraryField)
            fixed (char* lItineraryInput = lItineraryValue)
            fixed (char* lItineraryData = lItineraryPath)
                return LItineraryCommitEntry(
                    lConductSession, lItineraryBuffer, lItineraryName, nuint.CreateChecked(lItineraryStage.Length),
                    lItineraryKey, nuint.CreateChecked(lItineraryField.Length),
                    lItineraryInput, nuint.CreateChecked(lItineraryValue.Length),
                    lItineraryData, nuint.CreateChecked(lItineraryPath.Length));
        });
    }

    public LItineraryView LItineraryOrderRead(Guid lItineraryTab) =>
        LItineraryViewRead(lItineraryTab, (lConductSession, lItineraryBuffer, lItineraryContext, lItineraryOutput) =>
            LItineraryOrderEntry(
                lConductSession, lItineraryBuffer, lItineraryContext, &LItineraryValueAccept, lItineraryOutput));

    private LItineraryView LItineraryViewRead(Guid lItineraryTab, LItineraryReadAction lItineraryAction)
    {
        List<string> lItineraryList = [];
        using GCHandle<List<string>> lItineraryPin = new(lItineraryList);
        byte lItineraryFlag = default;
        byte lItineraryStanding = lConductEntrance.LConductTabRun(lItineraryTab, (lConductSession, lItineraryBuffer) =>
        {
            byte lItineraryOutput = default;
            byte lItineraryReply = lItineraryAction(
                lConductSession, lItineraryBuffer, GCHandle<List<string>>.ToIntPtr(lItineraryPin), &lItineraryOutput);
            lItineraryFlag = lItineraryOutput;
            return lItineraryReply;
        });
        return new(lItineraryStanding, lItineraryFlag, lItineraryList.ToArray());
    }

    public byte LItineraryOrderMove(
        Guid lItineraryTab, string lItineraryStage, int lItineraryDirection, string[] lItineraryFileList)
    {
        string lItineraryPath = string.Join('\0', lItineraryFileList);
        return lConductEntrance.LConductTabRun(lItineraryTab, (lConductSession, lItineraryBuffer) =>
        {
            fixed (char* lItineraryName = lItineraryStage)
            fixed (char* lItineraryData = lItineraryPath)
                return LItineraryMoveEntry(
                    lConductSession, lItineraryBuffer, lItineraryName, nuint.CreateChecked(lItineraryStage.Length),
                    lItineraryDirection, lItineraryData, nuint.CreateChecked(lItineraryPath.Length));
        });
    }
}
