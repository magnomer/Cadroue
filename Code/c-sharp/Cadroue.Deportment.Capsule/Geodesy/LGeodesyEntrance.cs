using System.Runtime.InteropServices;

namespace Cadroue.Capsule;

public sealed class LGeodesyEntrance
{
    private const string LGeodesyLibraryName = "user32.dll";
    private const string LGeodesyScaleLibrary = "shcore.dll";
    private const uint LGeodesyPrimaryFlag = 0x00000001;
    private const uint LGeodesyProbeFlag = 0x00000002;
    private const int LGeodesyScaleMode = 0;
    private const double LGeodesyBaseDensity = 96d;
    private static readonly LGeodesyScale LGeodesyScreenUnit = new(1, 1);

    private LGeodesyEntrance()
    {
    }

    public static LGeodesyEntrance LGeodesyEntranceCreate() => new();

    public bool LGeodesyEntranceValidate(LGeodesyBounds lGeodesyBounds) =>
        LGeodesyPlacement.LGeodesyPlacementValidate(lGeodesyBounds);

    public LGeodesyBounds LGeodesyEntranceRestore(
        nint lWindowPointer,
        LGeodesyBounds lGeodesyCurrent,
        LGeodesyBounds? lGeodesyBounds,
        double lWindowMinimumWidth,
        double lWindowMinimumHeight,
        double lWindowMaximumWidth,
        double lWindowMaximumHeight)
    {
        LGeodesyBounds lGeodesySystemArea = LGeodesyPrimaryRead();
        LGeodesyBounds lGeodesyPlacementBounds = LGeodesyPlacement.LGeodesyPlacementBuild(
            lGeodesyCurrent,
            lGeodesyBounds,
            lGeodesySystemArea,
            lWindowMinimumWidth,
            lWindowMinimumHeight);
        LGeodesyBounds lGeodesyWork = LGeodesyEntranceScan(lWindowPointer, lGeodesyPlacementBounds, lGeodesySystemArea);
        return LGeodesyPlacement.LGeodesyPlacementClamp(
            lGeodesyPlacementBounds,
            lGeodesyWork,
            lWindowMinimumWidth,
            lWindowMinimumHeight,
            lWindowMaximumWidth,
            lWindowMaximumHeight);
    }

    public LGeodesyTarget LGeodesyEntranceRestore(
        nint lWindowPointer,
        double? lGeodesyAbscissa,
        double? lGeodesyOrdinate,
        double lGeodesyWidth,
        double lGeodesyHeight,
        double lWindowMinimumWidth,
        double lWindowMinimumHeight)
    {
        LGeodesyBounds? lGeodesyProbe = lGeodesyAbscissa.HasValue
            && lGeodesyOrdinate.HasValue
            && double.IsFinite(lGeodesyAbscissa.Value)
            && double.IsFinite(lGeodesyOrdinate.Value)
                ? new LGeodesyBounds(lGeodesyAbscissa.Value, lGeodesyOrdinate.Value, lGeodesyWidth, lGeodesyHeight)
                : null;
        LGeodesyBounds lGeodesyWork = LGeodesyEntranceScan(lWindowPointer, lGeodesyProbe, LGeodesyPrimaryRead());
        return LGeodesyPlacement.LGeodesyPlacementResolve(
            lGeodesyAbscissa, lGeodesyOrdinate, lGeodesyWidth, lGeodesyHeight,
            lWindowMinimumWidth, lWindowMinimumHeight, lGeodesyWork);
    }

    private static LGeodesyBounds LGeodesyPrimaryRead() =>
        LGeodesyEntranceLoad(MonitorFromWindow(0, LGeodesyPrimaryFlag), LGeodesyScreenUnit) is { } lGeodesyArea
            ? LGeodesyPlacement.LGeodesyPlacementNormalize(lGeodesyArea.LGeodesyWork, lGeodesyArea.LGeodesyScale)
            : new LGeodesyBounds(0, 0, 0, 0);

    private static LGeodesyBounds LGeodesyEntranceScan(
        nint lWindowPointer, LGeodesyBounds? lGeodesyBounds, LGeodesyBounds lGeodesySystemArea)
    {
        LGeodesyScale lGeodesyScale = LGeodesyDensityRead(lWindowPointer);
        (LGeodesyArea LGeodesyWork, LGeodesyScale LGeodesyScale)? lGeodesyMonitorWork = lGeodesyBounds is null
            ? null
            : LGeodesyEntranceLoad(
                MonitorFromRect(LGeodesyPlacement.LGeodesyPlacementPrepare(lGeodesyBounds, lGeodesyScale),
                    LGeodesyProbeFlag),
                lGeodesyScale);
        (LGeodesyArea LGeodesyWork, LGeodesyScale LGeodesyScale)? lGeodesyCurrentWork =
            LGeodesyEntranceLoad(MonitorFromWindow(lWindowPointer, LGeodesyProbeFlag), lGeodesyScale);
        return LGeodesyPlacement.LGeodesyPlacementSelect(
            lGeodesySystemArea, lGeodesyMonitorWork, lGeodesyCurrentWork);
    }

    private static LGeodesyScale LGeodesyDensityRead(nint lWindowPointer)
    {
        if (lWindowPointer == 0)
        {
            return LGeodesyEntranceRead(MonitorFromWindow(0, LGeodesyPrimaryFlag), LGeodesyScreenUnit);
        }

        uint lGeodesyDensity = GetDpiForWindow(lWindowPointer);
        if (lGeodesyDensity > 0)
        {
            double lGeodesyRatio = (double)lGeodesyDensity / LGeodesyBaseDensity;
            return new LGeodesyScale(lGeodesyRatio, lGeodesyRatio);
        }

        return LGeodesyEntranceRead(MonitorFromWindow(lWindowPointer, LGeodesyProbeFlag), LGeodesyScreenUnit);
    }

    private static (LGeodesyArea LGeodesyWork, LGeodesyScale LGeodesyScale)? LGeodesyEntranceLoad(
        nint lGeodesyScreenReference, LGeodesyScale lGeodesyFallbackScale)
    {
        if (lGeodesyScreenReference == 0)
        {
            return null;
        }

        LGeodesyReport lReport = new() { LGeodesyNativeSize = Marshal.SizeOf<LGeodesyReport>() };
        if (!GetMonitorInfoW(lGeodesyScreenReference, ref lReport))
        {
            return null;
        }

        LGeodesyFrame lGeodesyWork = lReport.LGeodesyWorkFrame;
        LGeodesyScale lGeodesyMonitorScale = LGeodesyEntranceRead(lGeodesyScreenReference, lGeodesyFallbackScale);
        return (
            new LGeodesyArea(
                lGeodesyWork.LGeodesyLeftEdge,
                lGeodesyWork.LGeodesyTopEdge,
                lGeodesyWork.LGeodesyRightEdge - lGeodesyWork.LGeodesyLeftEdge,
                lGeodesyWork.LGeodesyBottomEdge - lGeodesyWork.LGeodesyTopEdge),
            lGeodesyMonitorScale);
    }

    private static LGeodesyScale LGeodesyEntranceRead(nint lGeodesyScreenReference, LGeodesyScale lGeodesyFallbackScale)
    {
        if (lGeodesyScreenReference != 0
            && GetDpiForMonitor(
                lGeodesyScreenReference, LGeodesyScaleMode,
                out uint lGeodesyHorizontalDensity, out uint lGeodesyVerticalDensity) == 0
            && lGeodesyHorizontalDensity > 0
            && lGeodesyVerticalDensity > 0)
        {
            return new LGeodesyScale(
                (double)lGeodesyHorizontalDensity / LGeodesyBaseDensity,
                (double)lGeodesyVerticalDensity / LGeodesyBaseDensity);
        }

        return lGeodesyFallbackScale;
    }

    [DllImport(LGeodesyScaleLibrary)]
    private static extern int GetDpiForMonitor(
        nint lMonitor, int lGeodesyMode, out uint lGeodesyHorizontalDensity, out uint lGeodesyVerticalDensity);

    [DllImport(LGeodesyLibraryName)]
    private static extern uint GetDpiForWindow(nint lWindow);

    [DllImport(LGeodesyLibraryName)]
    private static extern nint MonitorFromRect(int[] lCorners, uint lFlags);

    [DllImport(LGeodesyLibraryName)]
    private static extern nint MonitorFromWindow(nint lWindow, uint lFlags);

    [DllImport(LGeodesyLibraryName, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetMonitorInfoW(nint lMonitor, [In, Out] ref LGeodesyReport lReport);

    [StructLayout(LayoutKind.Sequential)]
    private struct LGeodesyFrame
    {
        internal int LGeodesyLeftEdge { get; set; }
        internal int LGeodesyTopEdge { get; set; }
        internal int LGeodesyRightEdge { get; set; }
        internal int LGeodesyBottomEdge { get; set; }
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LGeodesyReport
    {
        internal int LGeodesyNativeSize { get; set; }
        internal LGeodesyFrame LGeodesyScreenFrame { get; set; }
        internal LGeodesyFrame LGeodesyWorkFrame { get; set; }
        internal uint LGeodesyScreenFlags { get; set; }
    }
}
