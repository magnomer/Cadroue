using System.Runtime.InteropServices;
using System.Windows.Interop;

namespace Cadroue.Capsule;

public sealed class LPlinthEntrance
{
    private const int LPlinthStyleExtension = -20;
    private const int LPlinthStyleOwner = -8;
    private const nint LPlinthActivationSuppression = 0x08000000;
    private const nint LPlinthStyleTier = -2;
    private const uint LPlinthStyleFlags = 0x0013;

    public static LPlinthEntrance LPlinthEntranceCreate() => new();

    public void LPlinthEntranceSet(LPlinthTarget lPlinthTarget)
    {
        if (lPlinthTarget.LPlinthTargetOverlay is not HwndSource { Handle: not 0 } lPlinthSource
            || lPlinthTarget.LPlinthTargetOwner == 0)
        {
            return;
        }

        nint lPlinthOverlay = lPlinthSource.Handle;
        nint lPlinthOwner = lPlinthTarget.LPlinthTargetOwner;
        nint lPlinthStyle = LPlinthEntranceLoad(lPlinthOverlay, LPlinthStyleExtension) | LPlinthActivationSuppression;
        _ = LPlinthEntranceWrite(lPlinthOverlay, LPlinthStyleExtension, lPlinthStyle);
        _ = LPlinthEntranceWrite(lPlinthOverlay, LPlinthStyleOwner, lPlinthOwner);
        _ = LPlinthEntrancePlace(lPlinthOverlay, LPlinthStyleTier, 0, 0, 0, 0, LPlinthStyleFlags);
    }

    [DllImport("user32.dll", EntryPoint = "GetWindowLongPtrW")]
    private static extern nint LPlinthEntranceLoad(nint lPlinthWindow, int lPlinthIndex);

    [DllImport("user32.dll", EntryPoint = "SetWindowLongPtrW")]
    private static extern nint LPlinthEntranceWrite(nint lPlinthWindow, int lPlinthIndex, nint lPlinthValue);

    [DllImport("user32.dll", EntryPoint = "SetWindowPos")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static extern bool LPlinthEntrancePlace(nint lPlinthWindow, nint lPlinthTier, int lPlinthEdge,
        int lPlinthTop, int lPlinthWidth, int lPlinthHeight, uint lPlinthFlags);
}
