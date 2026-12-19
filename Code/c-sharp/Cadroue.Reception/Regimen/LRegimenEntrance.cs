#nullable enable

using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public sealed unsafe class LRegimenEntrance
{
    private readonly LConductEntrance lConductEntrance;
    private readonly delegate* unmanaged<void*, LRegimenInput*, byte*, byte*, nint,
        delegate* unmanaged<nint, byte*, nuint, void>, LRegimenVerdict> LRegimenGateEntry;
    private readonly delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LRegimenSnapshot*, void>, void>
        LRegimenReadEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, double, double, double, uint, byte*, LRegimenSampleStatus>
        LRegimenSampleEntry;
    private readonly delegate* unmanaged<void*, char*, nuint, double, nint,
        delegate* unmanaged<nint, LRegimenHistogramSnapshot*, void>, LRegimenHistogramStatus> LRegimenHistogramEntry;

    private LRegimenEntrance(LConductEntrance lConductEntrance, nint lConductLibrary)
    {
        this.lConductEntrance = lConductEntrance;
        LRegimenGateEntry = (delegate* unmanaged<void*, LRegimenInput*, byte*, byte*, nint,
            delegate* unmanaged<nint,
            byte*, nuint, void>, LRegimenVerdict>)
            NativeLibrary.GetExport(lConductLibrary, "regimen_gate_run");
        LRegimenReadEntry = (delegate* unmanaged<void*, byte*, nint, delegate* unmanaged<nint, LRegimenSnapshot*,
            void>,
            void>)
            NativeLibrary.GetExport(lConductLibrary, "regimen_read");
        LRegimenSampleEntry = (delegate* unmanaged<void*, char*, nuint, double, double, double, uint, byte*,
            LRegimenSampleStatus>)
            NativeLibrary.GetExport(lConductLibrary, "regimen_sample_read");
        LRegimenHistogramEntry = (delegate* unmanaged<void*, char*, nuint, double, nint,
            delegate* unmanaged<nint, LRegimenHistogramSnapshot*, void>, LRegimenHistogramStatus>)
            NativeLibrary.GetExport(lConductLibrary, "regimen_histogram_read");
    }

    public static LRegimenEntrance LRegimenEntranceCreate(
        LConductEntrance lConductEntrance, nint lConductLibrary) =>
        new(lConductEntrance, lConductLibrary);

    private const byte LRegimenEnableOrder = 0;
    private const byte LRegimenPersistOrder = 1;
    private const byte LRegimenInsetOrder = 3;
    private const byte LRegimenRatioOrder = 4;
    private const byte LRegimenOptionOrder = 5;
    private const byte LRegimenFlagOrder = 6;
    private const byte LRegimenCropOrder = 7;
    private const byte LRegimenBalanceOrder = 8;
    private const byte LRegimenColorOrder = 9;
    private const byte LRegimenCurveOrder = 10;

    private sealed class LRegimenHistogramSlot
    {
        public uint[] LRegimenHistogramMaster { get; set; } = [];
        public uint[] LRegimenHistogramRed { get; set; } = [];
        public uint[] LRegimenHistogramGreen { get; set; } = [];
        public uint[] LRegimenHistogramBlue { get; set; } = [];
    }

    public LRegimenView LRegimenEntranceRead(Guid lRegimenTab)
    {
        LConductBox<LRegimenView> lRegimenSlot = new();
        using GCHandle<LConductBox<LRegimenView>> lRegimenPin = new(lRegimenSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
            LIdentityEntrance.LIdentityRun(lRegimenTab, lIdentityBytes =>
                LRegimenReadEntry(
                    lConductSession,
                    lIdentityBytes,
                    GCHandle<LConductBox<LRegimenView>>.ToIntPtr(lRegimenPin),
                    &LRegimenViewAccept)));
        return lRegimenSlot.lConductValue!;
    }

    public LRegimenSampleReply LRegimenSampleRead(
        string lRegimenSource,
        double lRegimenCursor,
        double lRegimenAbscissa,
        double lRegimenOrdinate,
        uint lRegimenMethod)
    {
        LRegimenSampleStatus lRegimenStatus = default;
        LRegimenSampleColor lRegimenColor = default;
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (char* lRegimenSourceBuffer = lRegimenSource)
            {
                LRegimenSampleColor lRegimenSampleColor = default;
                lRegimenStatus = LRegimenSampleEntry(
                    lConductSession, lRegimenSourceBuffer,
                    nuint.CreateChecked(lRegimenSource.Length),
                    lRegimenCursor,
                    lRegimenAbscissa,
                    lRegimenOrdinate,
                    lRegimenMethod,
                    (byte*)&lRegimenSampleColor);
                lRegimenColor = lRegimenSampleColor;
            }
        });
        return new LRegimenSampleReply(
            lRegimenStatus,
            lRegimenColor.lRegimenSampleRed,
            lRegimenColor.lRegimenSampleGreen,
            lRegimenColor.lRegimenSampleBlue);
    }

    public LRegimenHistogramReply LRegimenHistogramRead(string lRegimenSource, double lRegimenCursor)
    {
        LRegimenHistogramSlot lRegimenSlot = new();
        LRegimenHistogramStatus lRegimenStatus = default;
        using GCHandle<LRegimenHistogramSlot> lRegimenPin = new(lRegimenSlot);
        lConductEntrance.LConductEntranceRun(lConductSession =>
        {
            fixed (char* lRegimenSourceBuffer = lRegimenSource)
            {
                lRegimenStatus = LRegimenHistogramEntry(
                    lConductSession,
                    lRegimenSourceBuffer,
                    nuint.CreateChecked(lRegimenSource.Length),
                    lRegimenCursor,
                    GCHandle<LRegimenHistogramSlot>.ToIntPtr(lRegimenPin),
                    &LRegimenHistogramAccept);
            }
        });
        return new LRegimenHistogramReply(
            lRegimenStatus,
            lRegimenSlot.LRegimenHistogramMaster,
            lRegimenSlot.LRegimenHistogramRed,
            lRegimenSlot.LRegimenHistogramGreen,
            lRegimenSlot.LRegimenHistogramBlue);
    }

    public LRegimenReply LRegimenSectionEnable(
        Guid lRegimenTab, ReadOnlySpan<string> lRegimenFilePaths, uint lRegimenSection, bool lRegimenFlag) =>
        LRegimenGateRun(LRegimenEnableOrder, lRegimenTab, lRegimenFlag, lRegimenSection, 0, 0, Guid.Empty,
            string.Empty, string.Empty, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, 0, 0);

    public LRegimenReply LRegimenSectionPersist(
        Guid lRegimenTab, ReadOnlySpan<string> lRegimenFilePaths, uint lRegimenSection, bool lRegimenFlag) =>
        LRegimenGateRun(LRegimenPersistOrder, lRegimenTab, lRegimenFlag, lRegimenSection, 0, 0, Guid.Empty,
            string.Empty, string.Empty, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, 0, 0);

    public LRegimenReply LRegimenInsetUpdate(
        Guid lRegimenTab, ReadOnlySpan<string> lRegimenFilePaths, uint lRegimenSlot, string lRegimenValue) =>
        LRegimenGateRun(LRegimenInsetOrder, lRegimenTab, false, lRegimenSlot, 0, 0, Guid.Empty,
            lRegimenValue, string.Empty, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, 0, 0);

    public LRegimenReply LRegimenRatioParse(
        Guid lRegimenTab, ReadOnlySpan<string> lRegimenFilePaths, string lRegimenWidth, string lRegimenHeight) =>
        LRegimenGateRun(LRegimenRatioOrder, lRegimenTab, false, 0, 0, 0, Guid.Empty,
            lRegimenWidth, lRegimenHeight, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, 0, 0);

    public LRegimenReply LRegimenOptionSelect(
        Guid lRegimenTab,
        ReadOnlySpan<string> lRegimenFilePaths,
        uint lRegimenOption,
        uint lRegimenFirstNumber,
        uint lRegimenSecondNumber) =>
        LRegimenGateRun(LRegimenOptionOrder, lRegimenTab, false, lRegimenOption, lRegimenFirstNumber,
            lRegimenSecondNumber,
            Guid.Empty, string.Empty, string.Empty, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, 0, 0);

    public LRegimenReply LRegimenFlagChange(
        Guid lRegimenTab, ReadOnlySpan<string> lRegimenFilePaths, uint lRegimenFlagCode, bool lRegimenValue) =>
        LRegimenGateRun(LRegimenFlagOrder, lRegimenTab, lRegimenValue, lRegimenFlagCode, 0, 0, Guid.Empty,
            string.Empty, string.Empty, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, 0, 0);

    public LRegimenReply LRegimenCropDraw(
        Guid lRegimenTab,
        ReadOnlySpan<string> lRegimenFilePaths,
        int lRegimenAbscissa,
        int lRegimenOrdinate,
        int lRegimenWidth,
        int lRegimenHeight,
        int lRegimenAxis,
        int lRegimenHorizontalAnchor,
        int lRegimenVerticalAnchor) =>
        LRegimenGateRun(LRegimenCropOrder, lRegimenTab, false, 0, 0, 0, Guid.Empty,
            string.Empty, string.Empty, lRegimenFilePaths,
            lRegimenAbscissa, lRegimenOrdinate, lRegimenWidth, lRegimenHeight,
            lRegimenAxis, lRegimenHorizontalAnchor, lRegimenVerticalAnchor, 0, 0);

    public LRegimenReply LRegimenBalanceApply(
        Guid lRegimenTab,
        ReadOnlySpan<string> lRegimenFilePaths,
        uint lRegimenBalanceCode,
        uint lRegimenBalanceInput,
        double lRegimenBalanceValue) =>
        LRegimenGateRun(LRegimenBalanceOrder, lRegimenTab, false, lRegimenBalanceCode, lRegimenBalanceInput, 0,
            Guid.Empty,
            string.Empty, string.Empty, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, lRegimenBalanceValue, 0);

    public LRegimenReply LRegimenColorApply(
        Guid lRegimenTab, ReadOnlySpan<string> lRegimenFilePaths, uint lRegimenColorCode, double lRegimenColorValue) =>
        LRegimenGateRun(LRegimenColorOrder, lRegimenTab, false, lRegimenColorCode, 0, 0, Guid.Empty,
            string.Empty, string.Empty, lRegimenFilePaths, 0, 0, 0, 0, 0, 0, 0, lRegimenColorValue, 0);

    public LRegimenReply LRegimenCurveApply(
        Guid lRegimenTab,
        ReadOnlySpan<string> lRegimenFilePaths,
        uint lRegimenCurveAction,
        uint lRegimenCurveChannel,
        bool lRegimenPointPresence,
        Guid lRegimenPointId,
        double lRegimenPointInput,
        double lRegimenPointOutput) =>
        LRegimenGateRun(LRegimenCurveOrder, lRegimenTab, lRegimenPointPresence, lRegimenCurveAction,
            lRegimenCurveChannel, 0,
            lRegimenPointId, string.Empty, string.Empty, lRegimenFilePaths,
            0, 0, 0, 0, 0, 0, 0, lRegimenPointInput, lRegimenPointOutput);

    private LRegimenReply LRegimenGateRun(
        byte lRegimenKind,
        Guid lRegimenTab,
        bool lRegimenFlag,
        uint lRegimenCode,
        uint lRegimenFirstNumber,
        uint lRegimenSecondNumber,
        Guid lRegimenPointId,
        string lRegimenFirstPayload,
        string lRegimenSecondPayload,
        ReadOnlySpan<string> lRegimenFilePaths,
        int lRegimenCropAbscissa,
        int lRegimenCropOrdinate,
        int lRegimenCropWidth,
        int lRegimenCropHeight,
        int lRegimenCropAxis,
        int lRegimenHorizontalAnchor,
        int lRegimenVerticalAnchor,
        double lRegimenFirstValue,
        double lRegimenSecondValue)
    {
        (char[] lRegimenPathUnits, nuint[] lRegimenPathLengths) =
            LProseEntrance.LProsePathsBuild(lRegimenFilePaths);
        LProseSlot lProseSlot = new();
        LRegimenVerdict lRegimenVerdict = default;
        byte lRegimenMarkerPresence = 0;
        Guid lRegimenPointMarker = Guid.Empty;
        using GCHandle<LProseSlot> lProsePin = new(lProseSlot);
        fixed (char* lRegimenFirstBuffer = lRegimenFirstPayload)
        fixed (char* lRegimenSecondBuffer = lRegimenSecondPayload)
        fixed (char* lRegimenUnitsBuffer = lRegimenPathUnits)
        fixed (nuint* lRegimenLengthsBuffer = lRegimenPathLengths)
        {
            char* lRegimenFirstPointer = lRegimenFirstBuffer;
            nuint lRegimenFirstLength = nuint.CreateChecked(lRegimenFirstPayload.Length);
            char* lRegimenSecondPointer = lRegimenSecondBuffer;
            nuint lRegimenSecondLength = nuint.CreateChecked(lRegimenSecondPayload.Length);
            char* lRegimenUnitsPointer = lRegimenUnitsBuffer;
            nuint* lRegimenLengthsPointer = lRegimenLengthsBuffer;
            nuint lRegimenPathCount = nuint.CreateChecked(lRegimenPathLengths.Length);
            lRegimenVerdict = lConductEntrance.LConductTabRun(lRegimenTab, (lConductSession, lRegimenTabBytes) =>
                LIdentityEntrance.LIdentityRun(lRegimenPointId, lRegimenPointBytes =>
                {
                    LIdentityBlock lRegimenMarkerBuffer = default;
                    LRegimenInput lRegimenInput = new()
                    {
                        lRegimenKind = lRegimenKind,
                        lRegimenFlag = Unsafe.BitCast<bool, byte>(lRegimenFlag),
                        lRegimenCode = lRegimenCode,
                        lRegimenFirstNumber = lRegimenFirstNumber,
                        lRegimenSecondNumber = lRegimenSecondNumber,
                        lRegimenTab = lRegimenTabBytes,
                        lRegimenPoint = lRegimenPointBytes,
                        lRegimenFirstPayload = lRegimenFirstPointer,
                        lRegimenFirstLength = lRegimenFirstLength,
                        lRegimenSecondPayload = lRegimenSecondPointer,
                        lRegimenSecondLength = lRegimenSecondLength,
                        lRegimenPathUnits = lRegimenUnitsPointer,
                        lRegimenPathLengths = lRegimenLengthsPointer,
                        lRegimenPathCount = lRegimenPathCount,
                        lRegimenCropAbscissa = lRegimenCropAbscissa,
                        lRegimenCropOrdinate = lRegimenCropOrdinate,
                        lRegimenCropWidth = lRegimenCropWidth,
                        lRegimenCropHeight = lRegimenCropHeight,
                        lRegimenCropAxis = lRegimenCropAxis,
                        lRegimenHorizontalAnchor = lRegimenHorizontalAnchor,
                        lRegimenVerticalAnchor = lRegimenVerticalAnchor,
                        lRegimenFirstValue = lRegimenFirstValue,
                        lRegimenSecondValue = lRegimenSecondValue
                    };
                    byte lRegimenMarkerFlag = 0;
                    LRegimenVerdict lRegimenResult = LRegimenGateEntry(
                        lConductSession,
                        &lRegimenInput,
                        (byte*)&lRegimenMarkerBuffer,
                        &lRegimenMarkerFlag,
                        GCHandle<LProseSlot>.ToIntPtr(lProsePin),
                        &LProseEntrance.LProseAccept);
                    lRegimenMarkerPresence = lRegimenMarkerFlag;
                    lRegimenPointMarker = LIdentityEntrance.LIdentityRead(lRegimenMarkerBuffer);
                    return lRegimenResult;
                }));
        }
        return new LRegimenReply(
            lRegimenVerdict,
            lRegimenMarkerPresence != 0,
            lRegimenPointMarker,
            lProseSlot.LProseValue);
    }

    private static LRegimenPointView[] LRegimenPointsRead(
        LRegimenPointSnapshot* lRegimenPoints, nuint lRegimenLength)
    {
        ReadOnlySpan<LRegimenPointSnapshot> lRegimenSpan = new(lRegimenPoints, int.CreateChecked(lRegimenLength));
        LRegimenPointView[] lRegimenList = new LRegimenPointView[lRegimenSpan.Length];
        var lRegimenReader = lRegimenSpan.GetEnumerator();
        foreach (ref LRegimenPointView lRegimenResult in lRegimenList.AsSpan())
        {
            lRegimenReader.MoveNext();
            ref readonly LRegimenPointSnapshot lRegimenPoint = ref lRegimenReader.Current;
            ReadOnlySpan<byte> lRegimenPointBytes = lRegimenPoint.lRegimenPointId;
            lRegimenResult = new LRegimenPointView(
                LIdentityEntrance.LIdentityRead(lRegimenPointBytes),
                lRegimenPoint.lRegimenPointInput,
                lRegimenPoint.lRegimenPointOutput);
        }
        return lRegimenList;
    }

    [UnmanagedCallersOnly]
    private static void LRegimenViewAccept(nint lRegimenContext, LRegimenSnapshot* lRegimenSnapshot)
    {
        ref readonly LRegimenSnapshot lRegimenData = ref *lRegimenSnapshot;
        GCHandle<LConductBox<LRegimenView>>.FromIntPtr(lRegimenContext).Target.lConductValue =
            LRegimenViewReader.LRegimenViewRead(
                in lRegimenData,
                LProseEntrance.LProseRead(lRegimenData.lRegimenPathBytes, lRegimenData.lRegimenPathLength),
                LRegimenPointsRead(lRegimenData.lRegimenCurveMaster, lRegimenData.lRegimenMasterLength),
                LRegimenPointsRead(lRegimenData.lRegimenCurveRed, lRegimenData.lRegimenRedLength),
                LRegimenPointsRead(lRegimenData.lRegimenCurveGreen, lRegimenData.lRegimenGreenLength),
                LRegimenPointsRead(lRegimenData.lRegimenCurveBlue, lRegimenData.lRegimenBlueLength));
    }

    [UnmanagedCallersOnly]
    private static void LRegimenHistogramAccept(
        nint lRegimenContext, LRegimenHistogramSnapshot* lRegimenSnapshot)
    {
        ref readonly LRegimenHistogramSnapshot lRegimenData = ref *lRegimenSnapshot;
        LRegimenHistogramSlot lRegimenSlot = GCHandle<LRegimenHistogramSlot>.FromIntPtr(lRegimenContext).Target;
        lRegimenSlot.LRegimenHistogramMaster =
            new ReadOnlySpan<uint>(lRegimenData.lRegimenHistogramMaster, 256).ToArray();
        lRegimenSlot.LRegimenHistogramRed =
            new ReadOnlySpan<uint>(lRegimenData.lRegimenHistogramRed, 256).ToArray();
        lRegimenSlot.LRegimenHistogramGreen =
            new ReadOnlySpan<uint>(lRegimenData.lRegimenHistogramGreen, 256).ToArray();
        lRegimenSlot.LRegimenHistogramBlue =
            new ReadOnlySpan<uint>(lRegimenData.lRegimenHistogramBlue, 256).ToArray();
    }
}
