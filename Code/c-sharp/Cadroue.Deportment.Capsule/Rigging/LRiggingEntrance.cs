using System.Runtime.InteropServices;
using System.Windows.Interop;
using SystemParameters = System.Windows.SystemParameters;

namespace Cadroue.Capsule;

public sealed class LRiggingEntrance
{
    private const string LRiggingLibraryUser = "user32.dll";
    private const string LRiggingLibraryMonitor = "MonitorFromWindow";
    private const string LRiggingLibraryInfo = "GetMonitorInfoW";
    private const int LRiggingLibraryLimit = 0x0024;
    private const uint LRiggingLibraryFlag = 0x00000002;

    private readonly HwndSourceHook _lRiggingEntranceProcedure;
    private readonly Dictionary<nint, HwndSource> _lRiggingEntranceSources = [];

    private LRiggingEntrance() => _lRiggingEntranceProcedure = LRiggingEntranceHandle;

    public static LRiggingEntrance LRiggingEntranceCreate() => new();

    public LRiggingReach LRiggingEntranceRead() =>
        new(SystemParameters.MinimumHorizontalDragDistance, SystemParameters.MinimumVerticalDragDistance);

    public bool LRiggingEntranceHook(nint lWindowPointer)
    {
        if (lWindowPointer == 0 || _lRiggingEntranceSources.ContainsKey(lWindowPointer))
        {
            return false;
        }

        if (HwndSource.FromHwnd(lWindowPointer) is not HwndSource lRiggingSource)
        {
            return false;
        }

        _lRiggingEntranceSources.Add(lWindowPointer, lRiggingSource);
        lRiggingSource.AddHook(_lRiggingEntranceProcedure);
        return true;
    }

    public bool LRiggingEntranceRelease(nint lWindowPointer)
    {
        if (lWindowPointer == 0 || !_lRiggingEntranceSources.Remove(lWindowPointer, out HwndSource? lRiggingSource))
        {
            return false;
        }

        lRiggingSource.RemoveHook(_lRiggingEntranceProcedure);
        return true;
    }

    private nint LRiggingEntranceHandle(
        nint lWindow, int lWindowMessage, nint lWindowWideParameter,
        nint lWindowLongParameter, ref bool lWindowHandledFlag)
    {
        if (lWindowMessage != LRiggingLibraryLimit) { return 0; }
        nint lRiggingMonitor = LRiggingEntranceFind(lWindow, LRiggingLibraryFlag);
        LRiggingMonitor lRiggingInfo = new() { lRiggingMonitorSize = Marshal.SizeOf<LRiggingMonitor>() };
        if (lRiggingMonitor == 0 || !LRiggingEntranceRead(lRiggingMonitor, ref lRiggingInfo))
        { return 0; }
        LRiggingLimits lRiggingLimits = Marshal.PtrToStructure<LRiggingLimits>(lWindowLongParameter);
        lRiggingLimits.lRiggingLimitsOrigin.lRiggingPointAbscissa =
            lRiggingInfo.lRiggingMonitorWork.lRiggingFrameWest - lRiggingInfo.lRiggingMonitorBounds.lRiggingFrameWest;
        lRiggingLimits.lRiggingLimitsOrigin.lRiggingPointOrdinate =
            lRiggingInfo.lRiggingMonitorWork.lRiggingFrameNorth - lRiggingInfo.lRiggingMonitorBounds.lRiggingFrameNorth;
        lRiggingLimits.lRiggingLimitsSize.lRiggingPointAbscissa =
            lRiggingInfo.lRiggingMonitorWork.lRiggingFrameEast - lRiggingInfo.lRiggingMonitorWork.lRiggingFrameWest;
        lRiggingLimits.lRiggingLimitsSize.lRiggingPointOrdinate =
            lRiggingInfo.lRiggingMonitorWork.lRiggingFrameSouth - lRiggingInfo.lRiggingMonitorWork.lRiggingFrameNorth;
        Marshal.StructureToPtr(lRiggingLimits, lWindowLongParameter, false);
        lWindowHandledFlag = true;
        return 0;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LRiggingPoint
    {
        internal int lRiggingPointAbscissa;
        internal int lRiggingPointOrdinate;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LRiggingFrame
    {
        internal int lRiggingFrameWest;
        internal int lRiggingFrameNorth;
        internal int lRiggingFrameEast;
        internal int lRiggingFrameSouth;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LRiggingMonitor
    {
        internal int lRiggingMonitorSize;
        internal LRiggingFrame lRiggingMonitorBounds;
        internal LRiggingFrame lRiggingMonitorWork;
        internal uint lRiggingMonitorFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LRiggingLimits
    {
        internal LRiggingPoint lRiggingLimitsReserve;
        internal LRiggingPoint lRiggingLimitsSize;
        internal LRiggingPoint lRiggingLimitsOrigin;
        internal LRiggingPoint lRiggingLimitsMinimum;
        internal LRiggingPoint lRiggingLimitsMaximum;
    }

    [DllImport(LRiggingLibraryUser, EntryPoint = LRiggingLibraryMonitor)]
    private static extern nint LRiggingEntranceFind(nint lWindowPointer, uint lRiggingFlags);

    [DllImport(LRiggingLibraryUser, EntryPoint = LRiggingLibraryInfo, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool LRiggingEntranceRead(nint lRiggingMonitor, ref LRiggingMonitor lRiggingInfo);
}
