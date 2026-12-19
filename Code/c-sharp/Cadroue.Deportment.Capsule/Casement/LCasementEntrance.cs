using System.Runtime.InteropServices;
using System.Windows.Interop;

namespace Cadroue.Capsule;

public sealed class LCasementEntrance
{
    private const string LCasementLibraryName = "user32.dll";
    private const int LCasementOwnerSlot = -8;
    private const int LCasementCloseMessage = 0x0010;
    private const int LCasementNormalMode = 1;
    private const int LCasementMaximizeMode = 3;
    private const int LCasementMinimizeMode = 6;
    private const int LCasementRestoreMode = 9;
    private const uint LCasementSizeFlag = 0x0001;
    private const uint LCasementMoveFlag = 0x0002;
    private const uint LCasementOrderFlag = 0x0004;
    private const uint LCasementActivateFlag = 0x0010;
    private const uint LCasementProbeFlag = 0x0002;
    private const double LCasementBaseDensity = 96d;
    private static readonly nint LCasementTopOrder = -1;
    private static readonly nint LCasementStandardOrder = -2;

    private LCasementEntrance()
    {
    }

    public static LCasementEntrance LCasementEntranceCreate() => new();

    public nint LCasementHandleRead(object? lCasementSource) =>
        lCasementSource is HwndSource lCasementHost ? lCasementHost.Handle : 0;

    public void LCasementOwnerSet(nint lCasementWindow, nint lCasementOwner)
    {
        if (lCasementWindow == 0) { return; }
        _ = SetWindowLongPtrW(lCasementWindow, LCasementOwnerSlot, lCasementOwner);
    }

    public void LCasementTopmostSet(nint lCasementWindow, bool lCasementTopState)
    {
        if (lCasementWindow == 0) { return; }
        _ = SetWindowPos(
            lCasementWindow,
            lCasementTopState ? LCasementTopOrder : LCasementStandardOrder,
            0, 0, 0, 0,
            LCasementMoveFlag | LCasementSizeFlag | LCasementActivateFlag);
    }

    public LCasementBounds? LCasementBoundsRead(nint lCasementWindow)
    {
        if (lCasementWindow == 0 || !GetWindowRect(lCasementWindow, out LCasementArea lCasementArea))
        {
            return null;
        }

        double lCasementFactor = LCasementFactorRead(lCasementWindow);
        return new LCasementBounds(
            lCasementArea.lCasementAreaWest * lCasementFactor,
            lCasementArea.lCasementAreaNorth * lCasementFactor,
            (lCasementArea.lCasementAreaEast - lCasementArea.lCasementAreaWest) * lCasementFactor,
            (lCasementArea.lCasementAreaSouth - lCasementArea.lCasementAreaNorth) * lCasementFactor);
    }

    public LCasementBounds? LCasementRestoreRead(nint lCasementWindow)
    {
        if (lCasementWindow == 0) { return null; }
        LCasementPlacement lCasementPlacement = new()
        {
            lCasementPlacementSize = Marshal.SizeOf<LCasementPlacement>(),
        };
        if (!GetWindowPlacement(lCasementWindow, ref lCasementPlacement)) { return null; }
        if (lCasementPlacement.lCasementPlacementMode == LCasementNormalMode)
        {
            return LCasementBoundsRead(lCasementWindow);
        }

        LCasementArea lCasementArea = lCasementPlacement.lCasementPlacementArea;
        int lCasementAbscissaOffset = 0;
        int lCasementOrdinateOffset = 0;
        nint lCasementMonitor = MonitorFromRect(ref lCasementArea, LCasementProbeFlag);
        LCasementMonitor lCasementInfo = new() { lCasementMonitorSize = Marshal.SizeOf<LCasementMonitor>() };
        if (lCasementMonitor != 0 && GetMonitorInfoW(lCasementMonitor, ref lCasementInfo))
        {
            lCasementAbscissaOffset =
                lCasementInfo.lCasementMonitorWork.lCasementAreaWest
                - lCasementInfo.lCasementMonitorBounds.lCasementAreaWest;
            lCasementOrdinateOffset =
                lCasementInfo.lCasementMonitorWork.lCasementAreaNorth
                - lCasementInfo.lCasementMonitorBounds.lCasementAreaNorth;
        }

        double lCasementFactor = LCasementFactorRead(lCasementWindow);
        return new LCasementBounds(
            (lCasementArea.lCasementAreaWest + lCasementAbscissaOffset) * lCasementFactor,
            (lCasementArea.lCasementAreaNorth + lCasementOrdinateOffset) * lCasementFactor,
            (lCasementArea.lCasementAreaEast - lCasementArea.lCasementAreaWest) * lCasementFactor,
            (lCasementArea.lCasementAreaSouth - lCasementArea.lCasementAreaNorth) * lCasementFactor);
    }

    public void LCasementBoundsSet(
        nint lCasementWindow,
        double? lCasementAbscissa,
        double? lCasementOrdinate,
        double lCasementWidth,
        double lCasementHeight)
    {
        if (lCasementWindow == 0) { return; }
        double lCasementScale = LCasementScaleRead(lCasementWindow);
        uint lCasementFlags = LCasementOrderFlag | LCasementActivateFlag;
        int lCasementLeftEdge = 0;
        int lCasementTopEdge = 0;
        if (lCasementAbscissa is { } lCasementOriginAbscissa && lCasementOrdinate is { } lCasementOriginOrdinate)
        {
            lCasementLeftEdge = (int)Math.Round(lCasementOriginAbscissa * lCasementScale);
            lCasementTopEdge = (int)Math.Round(lCasementOriginOrdinate * lCasementScale);
        }
        else
        {
            lCasementFlags |= LCasementMoveFlag;
        }

        int lCasementPixelWidth = Math.Max(1, (int)Math.Round(lCasementWidth * lCasementScale));
        int lCasementPixelHeight = Math.Max(1, (int)Math.Round(lCasementHeight * lCasementScale));
        _ = SetWindowPos(
            lCasementWindow, 0, lCasementLeftEdge, lCasementTopEdge,
            lCasementPixelWidth, lCasementPixelHeight, lCasementFlags);
    }

    public bool LCasementMinimizedCheck(nint lCasementWindow) => lCasementWindow != 0 && IsIconic(lCasementWindow);

    public bool LCasementMaximizedCheck(nint lCasementWindow) => lCasementWindow != 0 && IsZoomed(lCasementWindow);

    public void LCasementMinimizeRun(nint lCasementWindow)
    {
        if (lCasementWindow != 0) { _ = ShowWindow(lCasementWindow, LCasementMinimizeMode); }
    }

    public void LCasementMaximizeRun(nint lCasementWindow)
    {
        if (lCasementWindow != 0) { _ = ShowWindow(lCasementWindow, LCasementMaximizeMode); }
    }

    public void LCasementRestoreRun(nint lCasementWindow)
    {
        if (lCasementWindow != 0) { _ = ShowWindow(lCasementWindow, LCasementRestoreMode); }
    }

    public void LCasementActivateRun(nint lCasementWindow)
    {
        if (lCasementWindow != 0) { _ = SetForegroundWindow(lCasementWindow); }
    }

    public void LCasementCloseRun(nint lCasementWindow)
    {
        if (lCasementWindow != 0) { _ = SendMessageW(lCasementWindow, LCasementCloseMessage, 0, 0); }
    }

    private static double LCasementScaleRead(nint lCasementWindow)
    {
        uint lCasementDensity = GetDpiForWindow(lCasementWindow);
        return lCasementDensity > 0 ? lCasementDensity * (1d / LCasementBaseDensity) : 1d;
    }

    private static double LCasementFactorRead(nint lCasementWindow)
    {
        uint lCasementDensity = GetDpiForWindow(lCasementWindow);
        return lCasementDensity > 0 ? LCasementBaseDensity / (double)lCasementDensity : 1d;
    }

    [DllImport(LCasementLibraryName)]
    private static extern nint SetWindowLongPtrW(nint lWindow, int lIndex, nint lValue);

    [DllImport(LCasementLibraryName)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool SetWindowPos(
        nint lWindow, nint lInsertAfter, int lLeft, int lTop, int lWidth, int lHeight, uint lFlags);

    [DllImport(LCasementLibraryName)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetWindowRect(nint lWindow, out LCasementArea lArea);

    [DllImport(LCasementLibraryName)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetWindowPlacement(nint lWindow, ref LCasementPlacement lPlacement);

    [DllImport(LCasementLibraryName)]
    private static extern uint GetDpiForWindow(nint lWindow);

    [DllImport(LCasementLibraryName)]
    private static extern nint MonitorFromRect(ref LCasementArea lArea, uint lFlags);

    [DllImport(LCasementLibraryName, CharSet = CharSet.Unicode)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool GetMonitorInfoW(nint lMonitor, [In, Out] ref LCasementMonitor lInfo);

    [DllImport(LCasementLibraryName)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool ShowWindow(nint lWindow, int lCommand);

    [DllImport(LCasementLibraryName)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool IsIconic(nint lWindow);

    [DllImport(LCasementLibraryName)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool IsZoomed(nint lWindow);

    [DllImport(LCasementLibraryName)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool SetForegroundWindow(nint lWindow);

    [DllImport(LCasementLibraryName)]
    private static extern nint SendMessageW(nint lWindow, int lMessage, nint lWide, nint lLong);

    [StructLayout(LayoutKind.Sequential)]
    private struct LCasementPoint
    {
        internal int lCasementPointAbscissa;
        internal int lCasementPointOrdinate;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LCasementArea
    {
        internal int lCasementAreaWest;
        internal int lCasementAreaNorth;
        internal int lCasementAreaEast;
        internal int lCasementAreaSouth;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LCasementPlacement
    {
        internal int lCasementPlacementSize;
        internal int lCasementPlacementFlags;
        internal int lCasementPlacementMode;
        internal LCasementPoint lCasementPlacementMinimum;
        internal LCasementPoint lCasementPlacementMaximum;
        internal LCasementArea lCasementPlacementArea;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct LCasementMonitor
    {
        internal int lCasementMonitorSize;
        internal LCasementArea lCasementMonitorBounds;
        internal LCasementArea lCasementMonitorWork;
        internal uint lCasementMonitorFlags;
    }
}
