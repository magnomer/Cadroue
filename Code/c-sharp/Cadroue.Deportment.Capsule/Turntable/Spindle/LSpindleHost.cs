using System.Runtime.InteropServices;
using System.Windows.Interop;

namespace Cadroue.Capsule;

internal sealed class LSpindleHost : HwndHost
{
    private readonly Func<IntPtr, IntPtr> _lSpindleHostCreation;
    private readonly Action<IntPtr> _lSpindleHostDisposal;

    internal LSpindleHost(Func<IntPtr, IntPtr> lSpindleCreation, Action<IntPtr> lSpindleDisposal) =>
        (_lSpindleHostCreation, _lSpindleHostDisposal) = (lSpindleCreation, lSpindleDisposal);

    protected override HandleRef BuildWindowCore(HandleRef lParent) =>
        new(this, _lSpindleHostCreation(lParent.Handle));

    protected override void DestroyWindowCore(HandleRef lWindow) =>
        _lSpindleHostDisposal(lWindow.Handle);
}
