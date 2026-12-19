#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LEpisodeEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, ulong, LEpisodeEditInput*, LEpisodeVerdict>
        LEpisodeEditEntry;
    private readonly delegate* unmanaged<void*, ulong, nint, delegate* unmanaged<nint, LEpisodeSnapshot*, void>, void>
        LEpisodeReadEntry;
    private readonly delegate* unmanaged<void*, ulong, ulong*, nuint, byte, ulong, LEpisodeVerdict>
        LEpisodeSelectionEntry;

    private LEpisodeEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LEpisodeEditEntry = (delegate* unmanaged<void*, ulong, LEpisodeEditInput*, LEpisodeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "episode_edit_commit");
        LEpisodeReadEntry = (delegate* unmanaged<void*, ulong, nint, delegate* unmanaged<nint, LEpisodeSnapshot*,
            void>,
            void>)
            NativeLibrary.GetExport(lConductLibrary, "episode_read");
        LEpisodeSelectionEntry = (delegate* unmanaged<void*, ulong, ulong*, nuint, byte, ulong, LEpisodeVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "episode_selection_commit");
    }

    public static LEpisodeEntrance LEpisodeEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private const byte LEpisodeClearOrder = 0;
    private const byte LEpisodeSortOrder = 1;
    private const byte LEpisodeUndoOrder = 2;
    private const byte LEpisodeRedoOrder = 3;
    private const byte LEpisodeAddOrder = 4;
    private const byte LEpisodeOriginOrder = 5;
    private const byte LEpisodeEndOrder = 6;
    private const byte LEpisodeDivideOrder = 7;
    private const byte LEpisodeShadeOrder = 8;
    private const byte LEpisodeRemoveOrder = 9;
    private const byte LEpisodeGroupOrder = 10;
    private const byte LEpisodeNameOrder = 11;

    private delegate LEpisodeEditReply LEpisodeEditAction(void* lConductSession);

    public LEpisodeView LEpisodeEntranceRead(ulong lEpisodeOpening)
    {
        LConductBox<LEpisodeView> lEpisodeSlot = new();
        using GCHandle<LConductBox<LEpisodeView>> lEpisodePin = new(lEpisodeSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LEpisodeReadEntry(
                lConductSession,
                lEpisodeOpening,
                GCHandle<LConductBox<LEpisodeView>>.ToIntPtr(lEpisodePin),
                &LEpisodeViewAccept));
        return lEpisodeSlot.lConductValue!;
    }

    public LEpisodeVerdict LEpisodeSelectionSet(
        ulong lEpisodeOpening, ulong[] lEpisodeSelection, bool lEpisodeAnchorFlag, ulong lEpisodeAnchor)
    {
        LEpisodeVerdict lEpisodeVerdict = default;
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (ulong* lEpisodeSelectionBuffer = lEpisodeSelection)
            {
                lEpisodeVerdict = LEpisodeSelectionEntry(
                    lConductSession, lEpisodeOpening, lEpisodeSelectionBuffer,
                    nuint.CreateChecked(lEpisodeSelection.Length),
                    Unsafe.BitCast<bool, byte>(lEpisodeAnchorFlag), lEpisodeAnchor);
            }
        });
        return lEpisodeVerdict;
    }

    public LEpisodeEditReply LEpisodeEditClear(ulong lEpisodeOpening) =>
        LEpisodeSimpleRun(lEpisodeOpening, LEpisodeClearOrder, 0, 0);

    public LEpisodeEditReply LEpisodeEditSort(ulong lEpisodeOpening) =>
        LEpisodeSimpleRun(lEpisodeOpening, LEpisodeSortOrder, 0, 0);

    public LEpisodeEditReply LEpisodeEditUndo(ulong lEpisodeOpening) =>
        LEpisodeSimpleRun(lEpisodeOpening, LEpisodeUndoOrder, 0, 0);

    public LEpisodeEditReply LEpisodeEditRedo(ulong lEpisodeOpening) =>
        LEpisodeSimpleRun(lEpisodeOpening, LEpisodeRedoOrder, 0, 0);

    public LEpisodeEditReply LEpisodeMomentAdd(ulong lEpisodeOpening, TimeSpan lEpisodeMoment) =>
        LEpisodeMomentRun(lEpisodeOpening, LEpisodeAddOrder, lEpisodeMoment);

    public LEpisodeEditReply LEpisodeOriginSet(ulong lEpisodeOpening, TimeSpan lEpisodeMoment) =>
        LEpisodeMomentRun(lEpisodeOpening, LEpisodeOriginOrder, lEpisodeMoment);

    public LEpisodeEditReply LEpisodeEndSet(ulong lEpisodeOpening, TimeSpan lEpisodeMoment) =>
        LEpisodeMomentRun(lEpisodeOpening, LEpisodeEndOrder, lEpisodeMoment);

    public LEpisodeEditReply LEpisodeMomentDivide(ulong lEpisodeOpening, TimeSpan lEpisodeMoment) =>
        LEpisodeMomentRun(lEpisodeOpening, LEpisodeDivideOrder, lEpisodeMoment);

    public LEpisodeEditReply LEpisodeShadeSet(
        ulong lEpisodeOpening, ulong lEpisodeIdentity, bool lEpisodeConcealment) =>
        LEpisodeSimpleRun(
            lEpisodeOpening, LEpisodeShadeOrder, lEpisodeIdentity, Unsafe.BitCast<bool, byte>(lEpisodeConcealment));

    public LEpisodeEditReply LEpisodeSelectionRemove(ulong lEpisodeOpening, ulong[] lEpisodeSelection) =>
        LEpisodeEditRun(lConductSession =>
        {
            fixed (ulong* lEpisodeSelectionBuffer = lEpisodeSelection)
            {
                LEpisodeEditInput lEpisodeInput = new()
                {
                    lEpisodeEditKind = LEpisodeRemoveOrder,
                    lEpisodeSelectionPointer = lEpisodeSelectionBuffer,
                    lEpisodeSelectionCount = nuint.CreateChecked(lEpisodeSelection.Length)
                };
                return LEpisodeEntryRun(lConductSession, lEpisodeOpening, &lEpisodeInput);
            }
        });

    public LEpisodeEditReply LEpisodeGroupMove(
        ulong lEpisodeOpening, ulong[] lEpisodeOrder, ulong[] lEpisodeSelection,
        ulong lEpisodeAnchor, ulong lEpisodeTarget) =>
        LEpisodeEditRun(lConductSession =>
        {
            fixed (ulong* lEpisodeOrderBuffer = lEpisodeOrder)
            fixed (ulong* lEpisodeSelectionBuffer = lEpisodeSelection)
            {
                LEpisodeEditInput lEpisodeInput = new()
                {
                    lEpisodeEditKind = LEpisodeGroupOrder,
                    lEpisodeFirstWord = lEpisodeAnchor,
                    lEpisodeSecondWord = lEpisodeTarget,
                    lEpisodeOrderPointer = lEpisodeOrderBuffer,
                    lEpisodeOrderCount = nuint.CreateChecked(lEpisodeOrder.Length),
                    lEpisodeSelectionPointer = lEpisodeSelectionBuffer,
                    lEpisodeSelectionCount = nuint.CreateChecked(lEpisodeSelection.Length)
                };
                return LEpisodeEntryRun(lConductSession, lEpisodeOpening, &lEpisodeInput);
            }
        });

    public LEpisodeEditReply LEpisodeNameSet(
        ulong lEpisodeOpening, ulong lEpisodeIdentity,
        string lEpisodeName, string lEpisodePrefix, string lEpisodeSuffix) =>
        LEpisodeEditRun(lConductSession =>
        {
            fixed (char* lEpisodeNameBuffer = lEpisodeName)
            fixed (char* lEpisodePrefixBuffer = lEpisodePrefix)
            fixed (char* lEpisodeSuffixBuffer = lEpisodeSuffix)
            {
                LEpisodeNameInput lEpisodeNameInput = new()
                {
                    lEpisodeNameUnit = lEpisodeNameBuffer,
                    lEpisodeNameLength = nuint.CreateChecked(lEpisodeName.Length),
                    lEpisodePrefixUnit = lEpisodePrefixBuffer,
                    lEpisodePrefixLength = nuint.CreateChecked(lEpisodePrefix.Length),
                    lEpisodeSuffixUnit = lEpisodeSuffixBuffer,
                    lEpisodeSuffixLength = nuint.CreateChecked(lEpisodeSuffix.Length)
                };
                LEpisodeEditInput lEpisodeInput = new()
                {
                    lEpisodeEditKind = LEpisodeNameOrder,
                    lEpisodeFirstWord = lEpisodeIdentity,
                    lEpisodeNameInput = &lEpisodeNameInput
                };
                return LEpisodeEntryRun(lConductSession, lEpisodeOpening, &lEpisodeInput);
            }
        });

    private LEpisodeEditReply LEpisodeMomentRun(ulong lEpisodeOpening, byte lEpisodeOrder, TimeSpan lEpisodeMoment)
    {
        LHourglassParts lEpisodeParts = LHourglassEntrance.LHourglassWrite(lEpisodeMoment);
        return LEpisodeSimpleRun(
            lEpisodeOpening, lEpisodeOrder, lEpisodeParts.LHourglassLowWord, lEpisodeParts.LHourglassHighWord);
    }

    private LEpisodeEditReply LEpisodeSimpleRun(
        ulong lEpisodeOpening, byte lEpisodeOrder, ulong lEpisodeFirstWord, ulong lEpisodeSecondWord) =>
        LEpisodeEditRun(lConductSession =>
        {
            LEpisodeEditInput lEpisodeInput = new()
            {
                lEpisodeEditKind = lEpisodeOrder,
                lEpisodeFirstWord = lEpisodeFirstWord,
                lEpisodeSecondWord = lEpisodeSecondWord
            };
            return LEpisodeEntryRun(lConductSession, lEpisodeOpening, &lEpisodeInput);
        });

    private LEpisodeEditReply LEpisodeEditRun(LEpisodeEditAction lEpisodeAction)
    {
        LEpisodeEditReply lEpisodeReply = default;
        lConductEntrance.LConductEntranceRun(lConductSession => lEpisodeReply = lEpisodeAction(lConductSession));
        return lEpisodeReply;
    }

    private LEpisodeEditReply LEpisodeEntryRun(
        void* lConductSession, ulong lEpisodeOpening, LEpisodeEditInput* lEpisodeInput) =>
        new(LEpisodeEditEntry(lConductSession, lEpisodeOpening, lEpisodeInput));

    [UnmanagedCallersOnly]
    private static void LEpisodeViewAccept(nint lEpisodeContext, LEpisodeSnapshot* lEpisodeSnapshot)
    {
        ref readonly LEpisodeSnapshot lEpisodeData = ref *lEpisodeSnapshot;
        ReadOnlySpan<LEpisodeSectionSnapshot> lEpisodeSectionSpan = new(
            lEpisodeData.lEpisodeSections, int.CreateChecked(lEpisodeData.lEpisodeSectionsLength));
        LEpisodeSection[] lEpisodeSections = new LEpisodeSection[lEpisodeSectionSpan.Length];
        var lEpisodeReader = lEpisodeSectionSpan.GetEnumerator();
        foreach (ref LEpisodeSection lEpisodeResult in lEpisodeSections.AsSpan())
        {
            lEpisodeReader.MoveNext();
            ref readonly LEpisodeSectionSnapshot lEpisodeSection = ref lEpisodeReader.Current;
            lEpisodeResult = new LEpisodeSection(
                lEpisodeSection.lEpisodeIdentity,
                LProseEntrance.LProseRead(lEpisodeSection.lEpisodeNameBytes, lEpisodeSection.lEpisodeNameLength),
                LProseEntrance.LProseRead(lEpisodeSection.lEpisodePrefixBytes, lEpisodeSection.lEpisodePrefixLength),
                LProseEntrance.LProseRead(lEpisodeSection.lEpisodeSuffixBytes, lEpisodeSection.lEpisodeSuffixLength),
                LHourglassEntrance.LHourglassRead(
                    lEpisodeSection.lEpisodeOriginTail, lEpisodeSection.lEpisodeOriginHead),
                LHourglassEntrance.LHourglassRead(
                    lEpisodeSection.lEpisodeEndTail, lEpisodeSection.lEpisodeEndHead),
                lEpisodeSection.lEpisodeColor,
                lEpisodeSection.lEpisodeShade);
        }

        ReadOnlySpan<ulong> lEpisodeSelectionSpan = new(
            lEpisodeData.lEpisodeSelection, int.CreateChecked(lEpisodeData.lEpisodeSelectionLength));
        LEpisodeFacts lEpisodeFacts = new(
            lEpisodeData.lEpisodeFactsPresence != 0,
            LProseEntrance.LProseRead(lEpisodeData.lEpisodePathBytes, lEpisodeData.lEpisodePathLength),
            lEpisodeData.lEpisodeVideoPresence,
            lEpisodeData.lEpisodeAudioPresence,
            lEpisodeData.lEpisodeSizeKind,
            lEpisodeData.lEpisodeWidth,
            lEpisodeData.lEpisodeHeight,
            lEpisodeData.lEpisodeCodingPresence != 0,
            LProseEntrance.LProseRead(lEpisodeData.lEpisodeCodingBytes, lEpisodeData.lEpisodeCodingLength),
            lEpisodeData.lEpisodeRatePresence != 0,
            lEpisodeData.lEpisodeRateNumerator,
            lEpisodeData.lEpisodeRateDenominator,
            lEpisodeData.lEpisodeSampleratePresence != 0,
            lEpisodeData.lEpisodeSamplerate,
            lEpisodeData.lEpisodeChannelPresence != 0,
            lEpisodeData.lEpisodeChannel);

        GCHandle<LConductBox<LEpisodeView>>.FromIntPtr(lEpisodeContext).Target.lConductValue = new LEpisodeView(
            lEpisodeData.lEpisodeVerdict,
            lEpisodeData.lEpisodeReachPresence != 0,
            LHourglassEntrance.LHourglassRead(lEpisodeData.lEpisodeReachTail, lEpisodeData.lEpisodeReachHead),
            lEpisodeFacts,
            lEpisodeData.lEpisodeAnchorPresence != 0,
            lEpisodeData.lEpisodeAnchor,
            lEpisodeData.lEpisodeUndoAvailability != 0,
            lEpisodeData.lEpisodeRedoAvailability != 0,
            lEpisodeSections,
            lEpisodeSelectionSpan.ToArray());
    }
}
