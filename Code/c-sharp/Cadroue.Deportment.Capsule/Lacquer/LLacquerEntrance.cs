using System.Runtime.InteropServices;
using System.Windows.Interop;

namespace Cadroue.Capsule;

public sealed class LLacquerEntrance
{
    private const string LLacquerLibraryCompositor = "dwmapi.dll";
    private const string LLacquerLibraryShell = "shell32.dll";
    private const string LLacquerLibraryUser = "user32.dll";
    private const string LLacquerLibraryWriting = "DwmSetWindowAttribute";
    private const string LLacquerLibraryReading = "ExtractIconExW";
    private const string LLacquerLibrarySending = "SendMessageW";
    private const string LLacquerLibraryCleanup = "DestroyIcon";
    private const int LLacquerLibraryCorner = 33;
    private const int LLacquerLibraryCaption = 35;
    private const int LLacquerLibraryIcon = 0x0080;
    private const int LLacquerLibraryErasure = 0x0014;
    private const uint LLacquerLibraryCount = 1;

    private static readonly nint LLacquerLibraryMiniature = 0;
    private static readonly nint LLacquerLibraryGiant = 1;

    private readonly LLacquerSource _lLacquerEntranceSource;
    private readonly string? _lLacquerEntranceBinary;
    private readonly HwndSourceHook _lLacquerEntranceProcedure;
    private readonly Dictionary<nint, IReadOnlyList<LLacquerAnswer>> _lLacquerEntranceAnswers = [];
    private readonly Dictionary<nint, HwndSource> _lLacquerEntranceSources = [];
    private readonly Dictionary<nint, (nint, nint)> _lLacquerEntranceIcons = [];

    private LLacquerEntrance(LLacquerSource lLacquerSource, string? lProgram)
    {
        _lLacquerEntranceSource = lLacquerSource;
        _lLacquerEntranceBinary = lProgram;
        _lLacquerEntranceProcedure = LLacquerEntranceHandle;
    }

    public static LLacquerSource LLacquerEntrancePlatform { get; } = new(LLacquerEntranceCommit);

    public static LLacquerEntrance LLacquerEntranceCreate() =>
        LLacquerEntranceCreate(LLacquerEntrancePlatform, Environment.ProcessPath);

    public static LLacquerEntrance LLacquerEntranceCreate(LLacquerSource lLacquerSource, string? lProgram) =>
        new(lLacquerSource, lProgram);

    public LLacquerRuling LLacquerEntranceApply(nint lWindowPointer, LLacquerCaption lLacquerCaption)
    {
        if (lWindowPointer == 0)
        {
            return LLacquerRuling.LLacquerRulingPrematurity;
        }

        int lLacquerCornerResult = _lLacquerEntranceSource.LLacquerSourceWriter(
            lWindowPointer, LLacquerLibraryCorner, LLacquerEntranceResolve(lLacquerCaption.LLacquerCaptionCorner));
        int lLacquerColorResult = _lLacquerEntranceSource.LLacquerSourceWriter(
            lWindowPointer, LLacquerLibraryCaption, LLacquerEntranceFormat(lLacquerCaption));
        return lLacquerCornerResult < 0 || lLacquerColorResult < 0
            ? LLacquerRuling.LLacquerRulingRefusal
            : LLacquerRuling.LLacquerRulingAdoption;
    }

    public LLacquerRuling LLacquerEntranceLoad(nint lWindowPointer, int lLacquerIndex)
    {
        if (lWindowPointer == 0)
        {
            return LLacquerRuling.LLacquerRulingPrematurity;
        }

        if (_lLacquerEntranceBinary is not string lProgram)
        {
            return LLacquerRuling.LLacquerRulingAbsence;
        }

        _ = LLacquerEntranceFind(lProgram, lLacquerIndex,
            out nint lLacquerGiant, out nint lLacquerMiniature, LLacquerLibraryCount);
        if (lLacquerGiant == 0 && lLacquerMiniature == 0)
        {
            return LLacquerRuling.LLacquerRulingAbsence;
        }

        nint lLacquerGiantIcon = lLacquerGiant != 0 ? lLacquerGiant : lLacquerMiniature;
        nint lLacquerMiniatureIcon = lLacquerMiniature != 0 ? lLacquerMiniature : lLacquerGiant;
        _ = LLacquerEntranceDispatch(lWindowPointer, LLacquerLibraryIcon,
            LLacquerLibraryMiniature, lLacquerMiniatureIcon);
        _ = LLacquerEntranceDispatch(lWindowPointer, LLacquerLibraryIcon, LLacquerLibraryGiant, lLacquerGiantIcon);

        if (_lLacquerEntranceIcons.Remove(lWindowPointer, out (nint, nint) lLacquerIcon))
        {
            LLacquerEntranceClear(lLacquerIcon.Item1, lLacquerIcon.Item2);
        }

        _lLacquerEntranceIcons.Add(lWindowPointer, (lLacquerGiant, lLacquerMiniature));
        return LLacquerRuling.LLacquerRulingAdoption;
    }

    public LLacquerRuling LLacquerEntranceHook(nint lWindowPointer, IReadOnlyList<LLacquerAnswer> lLacquerAnswers)
    {
        if (lWindowPointer == 0)
        {
            return LLacquerRuling.LLacquerRulingPrematurity;
        }

        if (_lLacquerEntranceSources.ContainsKey(lWindowPointer))
        {
            return LLacquerRuling.LLacquerRulingPresence;
        }

        if (HwndSource.FromHwnd(lWindowPointer) is not HwndSource lLacquerSource)
        {
            return LLacquerRuling.LLacquerRulingRefusal;
        }

        _ = _lLacquerEntranceAnswers.Remove(lWindowPointer);
        _lLacquerEntranceAnswers.Add(lWindowPointer, lLacquerAnswers);
        _lLacquerEntranceSources.Add(lWindowPointer, lLacquerSource);
        lLacquerSource.AddHook(_lLacquerEntranceProcedure);
        return LLacquerRuling.LLacquerRulingAttachment;
    }

    public LLacquerRuling LLacquerEntranceRelease(nint lWindowPointer)
    {
        if (lWindowPointer == 0)
        {
            return LLacquerRuling.LLacquerRulingRefusal;
        }

        bool lLacquerHookFlag = _lLacquerEntranceAnswers.Remove(lWindowPointer);
        if (_lLacquerEntranceSources.Remove(lWindowPointer, out HwndSource? lLacquerSource))
        {
            lLacquerSource.RemoveHook(_lLacquerEntranceProcedure);
            lLacquerHookFlag = true;
        }

        bool lLacquerIconFound = _lLacquerEntranceIcons.Remove(lWindowPointer, out (nint, nint) lLacquerIcon);
        if (lLacquerIconFound)
        {
            LLacquerEntranceClear(lLacquerIcon.Item1, lLacquerIcon.Item2);
        }

        return lLacquerHookFlag || lLacquerIconFound
            ? LLacquerRuling.LLacquerRulingDetachment
            : LLacquerRuling.LLacquerRulingVacancy;
    }

    private nint LLacquerEntranceHandle(nint lWindow, int lWindowMessage, nint lWindowWideParameter,
        nint lWindowLongParameter, ref bool lWindowHandledFlag)
    {
        if (_lLacquerEntranceAnswers.TryGetValue(lWindow, out IReadOnlyList<LLacquerAnswer>? lLacquerAnswers))
        {
            return LLacquerEntranceMatch(lLacquerAnswers, lWindowMessage, ref lWindowHandledFlag);
        }

        return 0;
    }

    private static void LLacquerEntranceClear(nint lLacquerPriorGiant, nint lLacquerPriorMiniature)
    {
        if (lLacquerPriorGiant != 0)
        {
            _ = LLacquerEntranceRemove(lLacquerPriorGiant);
        }

        if (lLacquerPriorMiniature != 0 && lLacquerPriorMiniature != lLacquerPriorGiant)
        {
            _ = LLacquerEntranceRemove(lLacquerPriorMiniature);
        }
    }

    private static nint LLacquerEntranceMatch(
        IReadOnlyList<LLacquerAnswer> lLacquerAnswers, int lWindowMessage, ref bool lWindowHandledFlag)
    {
        foreach (LLacquerAnswer lLacquerAnswer in lLacquerAnswers)
        {
            if (LLacquerEntranceResolve(lLacquerAnswer.LLacquerAnswerMessage) == lWindowMessage)
            {
                lWindowHandledFlag = true;
                return lLacquerAnswer.LLacquerAnswerResult;
            }
        }

        return 0;
    }

    private static int LLacquerEntranceResolve(LLacquerCorner lLacquerCorner) => lLacquerCorner switch
    {
        LLacquerCorner.LLacquerCornerSquare => 1,
        LLacquerCorner.LLacquerCornerRounding => 2,
        LLacquerCorner.LLacquerCornerSoftening => 3,
        _ => 0,
    };

    private static int LLacquerEntranceFormat(LLacquerCaption lLacquerCaption) =>
        lLacquerCaption.LLacquerCaptionRed | (lLacquerCaption.LLacquerCaptionGreen << 8)
        | (lLacquerCaption.LLacquerCaptionBlue << 16);

    private static int LLacquerEntranceResolve(LLacquerMessage lLacquerMessage) => lLacquerMessage switch
    {
        LLacquerMessage.LLacquerMessageErasure => LLacquerLibraryErasure,
        _ => 0,
    };

    private static int LLacquerEntranceCommit(nint lWindowPointer, int lWindowAttribute, int lWindowAttributeValue) =>
        LLacquerEntranceUpdate(lWindowPointer, lWindowAttribute, ref lWindowAttributeValue, sizeof(int));

    [DllImport(LLacquerLibraryCompositor, EntryPoint = LLacquerLibraryWriting)]
    private static extern int LLacquerEntranceUpdate(nint lHandle, int lAttribute, ref int lValue, int lSize);

    [DllImport(LLacquerLibraryShell, EntryPoint = LLacquerLibraryReading, CharSet = CharSet.Unicode)]
    private static extern uint LLacquerEntranceFind(
        string lFile, int lIndex, out nint lLarge, out nint lSmall, uint lCount);

    [DllImport(LLacquerLibraryUser, EntryPoint = LLacquerLibrarySending)]
    private static extern nint LLacquerEntranceDispatch(nint lHandle, int lMessage, nint lWide, nint lLong);

    [DllImport(LLacquerLibraryUser, EntryPoint = LLacquerLibraryCleanup)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool LLacquerEntranceRemove(nint lIcon);
}
