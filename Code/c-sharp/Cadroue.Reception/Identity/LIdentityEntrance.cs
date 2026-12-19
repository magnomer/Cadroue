using System;

namespace Cadroue.Reception;

public static class LIdentityEntrance
{
    public static Guid LIdentityRead(ReadOnlySpan<byte> lIdentityBytes) =>
        new(lIdentityBytes, bigEndian: true);

    public static void LIdentityWrite(Guid lIdentityValue, Span<byte> lIdentityBytes) =>
        lIdentityValue.TryWriteBytes(lIdentityBytes, bigEndian: true, out _);

    internal unsafe delegate Value LIdentityAction<Value>(byte* lIdentityBytes);

    internal unsafe delegate void LIdentityOperation(byte* lIdentityBytes);

    internal static unsafe Value LIdentityRun<Value>(Guid lIdentityValue, LIdentityAction<Value> lIdentityAction)
    {
        Span<byte> lIdentityBuffer = stackalloc byte[16];
        LIdentityWrite(lIdentityValue, lIdentityBuffer);
        fixed (byte* lIdentityBytes = lIdentityBuffer)
        {
            return lIdentityAction(lIdentityBytes);
        }
    }

    internal static unsafe void LIdentityRun(Guid lIdentityValue, LIdentityOperation lIdentityOperation)
    {
        Span<byte> lIdentityBuffer = stackalloc byte[16];
        LIdentityWrite(lIdentityValue, lIdentityBuffer);
        fixed (byte* lIdentityBytes = lIdentityBuffer)
        {
            lIdentityOperation(lIdentityBytes);
        }
    }
}
