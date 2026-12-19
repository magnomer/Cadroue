#nullable enable

using System;
using System.Buffers.Binary;
using System.Runtime.InteropServices;
using System.Text;

namespace Cadroue.Reception;

internal static class LChandlerReader
{
    [UnmanagedCallersOnly]
    internal static unsafe void LChandlerStatusAccept(nint lChandlerContext, LChandlerStatusItem* lChandlerItem) =>
        GCHandle<LConductBox<(bool, LChandlerStatus)>>.FromIntPtr(lChandlerContext).Target.lConductValue =
            (true, LChandlerStatusRead(in *lChandlerItem));

    internal static LChandlerNotice LChandlerNoticeRead(byte[] lChandlerPayload)
    {
        ReadOnlySpan<byte> lChandlerSpan = lChandlerPayload.AsSpan();
        LChandlerMode lChandlerMode = MemoryMarshal.Read<LChandlerMode>(lChandlerSpan.Slice(0, 1));
        LChandlerNoticeKind lChandlerKind = MemoryMarshal.Read<LChandlerNoticeKind>(lChandlerSpan.Slice(1, 1));
        if (lChandlerKind == LChandlerNoticeKind.LChandlerNoticeRatio)
        {
            double lChandlerRatio = BinaryPrimitives.ReadDoubleLittleEndian(lChandlerSpan.Slice(2, 8));
            return new LChandlerNotice(
                lChandlerMode, lChandlerKind, lChandlerRatio, false, false, string.Empty, string.Empty);
        }

        if (lChandlerKind == LChandlerNoticeKind.LChandlerNoticeCompletion)
        {
            bool lChandlerInstalledFlag = MemoryMarshal.Read<byte>(lChandlerSpan.Slice(2, 1)) != 0;
            bool lChandlerLibraryPresence = MemoryMarshal.Read<byte>(lChandlerSpan.Slice(3, 1)) != 0;
            string lChandlerLibraryFolder = lChandlerLibraryPresence
                ? Encoding.UTF8.GetString(lChandlerSpan.Slice(
                    8,
                    int.CreateChecked(BinaryPrimitives.ReadUInt32LittleEndian(lChandlerSpan.Slice(4, 4)))))
                : string.Empty;
            return new LChandlerNotice(
                lChandlerMode, lChandlerKind, 0, lChandlerInstalledFlag,
                lChandlerLibraryPresence, lChandlerLibraryFolder, string.Empty);
        }

        if (lChandlerKind == LChandlerNoticeKind.LChandlerNoticeFailure)
        {
            string lChandlerDetail = Encoding.UTF8.GetString(lChandlerSpan.Slice(2));
            return new LChandlerNotice(
                lChandlerMode, lChandlerKind, 0, false, false, string.Empty, lChandlerDetail);
        }

        return new LChandlerNotice(
            lChandlerMode, lChandlerKind, 0, false, false, string.Empty, string.Empty);
    }

    private static unsafe LChandlerStatus LChandlerStatusRead(ref readonly LChandlerStatusItem lChandlerData)
    {
        bool lChandlerLibraryPresence = lChandlerData.lChandlerLibraryFolder.lChandlerPresence != 0;
        string lChandlerLibraryFolder = lChandlerLibraryPresence
            ? LChandlerEntrance.LChandlerStringRead(lChandlerData.lChandlerLibraryFolder.lChandlerValue)
            : string.Empty;
        return new LChandlerStatus(
            lChandlerData.lChandlerInstalledFlag != 0,
            lChandlerData.lChandlerRunningFlag != 0,
            lChandlerData.lChandlerRatio,
            lChandlerLibraryPresence,
            lChandlerLibraryFolder);
    }
}
