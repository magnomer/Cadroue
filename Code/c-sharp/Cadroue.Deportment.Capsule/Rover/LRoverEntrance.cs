using System.IO;
using System.Runtime.InteropServices;

namespace Cadroue.Capsule;

public sealed class LRoverEntrance
{
    private const string LRoverLibraryObject = "ole32.dll";
    private const string LRoverLibraryShell = "shell32.dll";
    private const string LRoverEntryCreation = "CoCreateInstance";
    private const string LRoverEntryLookup = "SHCreateItemFromParsingName";
    private const uint LRoverClassContext = 0x1;
    private const uint LRoverPathMode = 0x80058000;
    private const uint LRoverOverwriteFlag = 0x00000002;
    private const uint LRoverStableFlag = 0x00000008;
    private const uint LRoverFolderFlag = 0x00000020;
    private const uint LRoverSystemFlag = 0x00000040;
    private const uint LRoverMultipleFlag = 0x00000200;
    private const uint LRoverPathFlag = 0x00000800;
    private const uint LRoverFileFlag = 0x00001000;
    private const int LRoverCancelCode = unchecked((int)0x800704C7);

    private static readonly Guid LRoverOpenClass = new("DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7");
    private static readonly Guid LRoverSaveClass = new("C0B4E2F3-BA21-4773-8DBA-335EC946EB8B");
    private static readonly Guid LRoverDialogKey = new("42f85136-db7e-439c-85f1-e4075d135fc8");
    private static readonly Guid LRoverItemKey = new("43826d1e-e718-42ee-bc55-a1e261c37bfe");

    private readonly Func<nint>? _lRoverOwner;

    private LRoverEntrance(Func<nint>? lRoverOwner) => _lRoverOwner = lRoverOwner;

    public static LRoverEntrance LRoverEntranceCreate(Func<nint>? lRoverOwner = null) =>
        new(lRoverOwner);

    public LRoverAnswer LRoverEntranceShow(LRoverSheet lRoverSheet) =>
        LRoverEntranceShow(_lRoverOwner?.Invoke() ?? 0, lRoverSheet);

    public LRoverAnswer LRoverEntranceShow(nint lRoverOwner, LRoverSheet lRoverSheet)
    {
        if (lRoverOwner == 0)
        {
            return new LRoverOwnerAbsence();
        }

        bool lRoverFolderMode = lRoverSheet.LRoverSheetKind
            is LRoverKind.LRoverKindFolder or LRoverKind.LRoverKindFolders;
        LRoverPattern[]? lRoverPatterns = lRoverFolderMode
            ? []
            : LRoverEntranceParse(lRoverSheet.LRoverSheetPattern);
        if (lRoverPatterns is null)
        {
            return new LRoverRefusal();
        }

        Guid lRoverClass = lRoverSheet.LRoverSheetKind == LRoverKind.LRoverKindDestination
            ? LRoverSaveClass
            : LRoverOpenClass;
        Guid lRoverKey = LRoverDialogKey;
        if (LRoverEntranceBuild(
                ref lRoverClass, 0, LRoverClassContext, ref lRoverKey, out object? lRoverObject) < 0
            || lRoverObject is not LRoverDialog lRoverDialog)
        {
            return new LRoverRefusal();
        }

        try
        {
            LRoverEntrancePrepare(lRoverDialog, lRoverSheet, lRoverPatterns, lRoverFolderMode);
            int lRoverResult = lRoverDialog.LRoverShow(lRoverOwner);
            if (lRoverResult == LRoverCancelCode)
            {
                return new LRoverCancellation();
            }

            if (lRoverResult < 0)
            {
                return new LRoverRefusal();
            }

            IReadOnlyList<string> lRoverPaths = LRoverItemsRead(lRoverDialog, lRoverSheet.LRoverSheetKind);
            return lRoverPaths.Count == 0 ? new LRoverCancellation() : new LRoverSelection(lRoverPaths);
        }
        catch (COMException)
        {
            return new LRoverRefusal();
        }
        finally
        {
            _ = Marshal.ReleaseComObject(lRoverDialog);
        }
    }

    private static void LRoverEntrancePrepare(
        LRoverDialog lRoverDialog,
        LRoverSheet lRoverSheet,
        LRoverPattern[] lRoverPatterns,
        bool lRoverFolderMode)
    {
        lRoverDialog.LRoverOptionRead(out uint lRoverOptions);
        lRoverOptions |= LRoverSystemFlag | LRoverStableFlag | LRoverPathFlag;
        lRoverOptions |= lRoverSheet.LRoverSheetKind switch
        {
            LRoverKind.LRoverKindFile => LRoverFileFlag,
            LRoverKind.LRoverKindFiles => LRoverFileFlag | LRoverMultipleFlag,
            LRoverKind.LRoverKindFolder => LRoverFolderFlag,
            LRoverKind.LRoverKindFolders => LRoverFolderFlag | LRoverMultipleFlag,
            _ => LRoverOverwriteFlag,
        };
        lRoverDialog.LRoverOptionSet(lRoverOptions);

        if (lRoverSheet.LRoverSheetTitle.Length > 0)
        {
            lRoverDialog.LRoverTitleSet(lRoverSheet.LRoverSheetTitle);
        }

        if (lRoverSheet.LRoverSheetFolder.Length > 0 && Directory.Exists(lRoverSheet.LRoverSheetFolder))
        {
            Guid lRoverItemKey = LRoverItemKey;
            if (LRoverEntranceFind(
                    lRoverSheet.LRoverSheetFolder, 0, ref lRoverItemKey, out LRoverItem? lRoverFolder) == 0
                && lRoverFolder is not null)
            {
                try
                {
                    lRoverDialog.LRoverFolderSet(lRoverFolder);
                }
                finally
                {
                    _ = Marshal.ReleaseComObject(lRoverFolder);
                }
            }
        }

        if (lRoverFolderMode)
        {
            return;
        }

        if (lRoverPatterns.Length > 0)
        {
            lRoverDialog.LRoverPatternSet((uint)lRoverPatterns.Length, lRoverPatterns);
            lRoverDialog.LRoverIndexSet(1);
        }

        if (lRoverSheet.LRoverSheetName.Length > 0)
        {
            lRoverDialog.LRoverNameSet(lRoverSheet.LRoverSheetName);
        }

        string lRoverExtension = lRoverSheet.LRoverSheetExtension.TrimStart('.');
        if (lRoverExtension.Length > 0)
        {
            lRoverDialog.LRoverExtensionSet(lRoverExtension);
        }
    }

    private static LRoverPattern[]? LRoverEntranceParse(string lRoverPattern)
    {
        if (lRoverPattern.Length == 0)
        {
            return [];
        }

        string[] lRoverParts = lRoverPattern.Split('|');
        if (lRoverParts.Length % 2 != 0)
        {
            return null;
        }

        List<LRoverPattern> lRoverResult = new(lRoverParts.Length / 2);
        IEnumerable<string> lRoverSequence = lRoverParts;
        using IEnumerator<string> lRoverCursor = lRoverSequence.GetEnumerator();
        while (lRoverCursor.MoveNext())
        {
            string lRoverName = lRoverCursor.Current;
            if (!lRoverCursor.MoveNext() || string.IsNullOrWhiteSpace(lRoverCursor.Current))
            {
                return null;
            }

            lRoverResult.Add(new LRoverPattern
            {
                LRoverPatternName = lRoverName,
                LRoverPatternMask = lRoverCursor.Current,
            });
        }

        return [.. lRoverResult];
    }

    private static IReadOnlyList<string> LRoverItemsRead(LRoverDialog lRoverDialog, LRoverKind lRoverKind)
    {
        if (lRoverKind is LRoverKind.LRoverKindFiles or LRoverKind.LRoverKindFolders
            && lRoverDialog is LRoverPickerDialog lRoverPicker)
        {
            lRoverPicker.LRoverResultsRead(out LRoverList lRoverList);
            try
            {
                lRoverList.LRoverCountRead(out uint lRoverCount);
                List<string> lRoverPaths = new((int)lRoverCount);
                for (uint lRoverIndex = 0; lRoverIndex < lRoverCount; lRoverIndex++)
                {
                    lRoverList.LRoverItemRead(lRoverIndex, out LRoverItem lRoverItem);
                    try
                    {
                        string lRoverPath = LRoverPathRead(lRoverItem);
                        if (lRoverPath.Length > 0)
                        {
                            lRoverPaths.Add(lRoverPath);
                        }
                    }
                    finally
                    {
                        _ = Marshal.ReleaseComObject(lRoverItem);
                    }
                }

                return lRoverPaths;
            }
            finally
            {
                _ = Marshal.ReleaseComObject(lRoverList);
            }
        }

        lRoverDialog.LRoverResultRead(out LRoverItem lRoverResultItem);
        try
        {
            string lRoverPath = LRoverPathRead(lRoverResultItem);
            return lRoverPath.Length > 0 ? [lRoverPath] : [];
        }
        finally
        {
            _ = Marshal.ReleaseComObject(lRoverResultItem);
        }
    }

    private static string LRoverPathRead(LRoverItem lRoverItem)
    {
        nint lRoverPointer = 0;
        try
        {
            lRoverItem.LRoverNameRead(LRoverPathMode, out lRoverPointer);
            return Marshal.PtrToStringUni(lRoverPointer) ?? string.Empty;
        }
        finally
        {
            if (lRoverPointer != 0)
            {
                Marshal.FreeCoTaskMem(lRoverPointer);
            }
        }
    }

    [DllImport(LRoverLibraryObject, EntryPoint = LRoverEntryCreation)]
    private static extern int LRoverEntranceBuild(
        ref Guid lRoverClass,
        nint lRoverOuter,
        uint lRoverContext,
        ref Guid lRoverKey,
        [MarshalAs(UnmanagedType.Interface)] out object? lRoverInstance);

    [DllImport(LRoverLibraryShell, EntryPoint = LRoverEntryLookup, CharSet = CharSet.Unicode)]
    private static extern int LRoverEntranceFind(
        string lRoverPath,
        nint lRoverContext,
        ref Guid lRoverKey,
        [MarshalAs(UnmanagedType.Interface)] out LRoverItem? lRoverItem);

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct LRoverPattern
    {
        internal string LRoverPatternName { get; set; }
        internal string LRoverPatternMask { get; set; }
    }

    [ComImport]
    [Guid("43826d1e-e718-42ee-bc55-a1e261c37bfe")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface LRoverItem
    {
        void LRoverItemAttach(nint lRoverContext, ref Guid lRoverHandler, ref Guid lRoverKey, out nint lRoverResult);
        void LRoverParentRead(out LRoverItem lRoverParent);
        void LRoverNameRead(uint lRoverMode, out nint lRoverName);
    }

    [ComImport]
    [Guid("b63ea76d-1f85-456f-a19c-48159efa858b")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface LRoverList
    {
        void LRoverListAttach(nint lRoverContext, ref Guid lRoverHandler, ref Guid lRoverKey, out nint lRoverResult);
        void LRoverStoreRead(int lRoverFlag, ref Guid lRoverKey, out nint lRoverStore);
        void LRoverDetailRead(nint lRoverKey, ref Guid lRoverKeyItem, out nint lRoverList);
        void LRoverFlagRead(int lRoverMode, uint lRoverMask, out uint lRoverResult);
        void LRoverCountRead(out uint lRoverCount);
        void LRoverItemRead(uint lRoverIndex, out LRoverItem lRoverItem);
    }

    [ComImport]
    [Guid("42f85136-db7e-439c-85f1-e4075d135fc8")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface LRoverDialog
    {
        [PreserveSig]
        int LRoverShow(nint lRoverOwner);
        void LRoverPatternSet(uint lRoverCount, [In, MarshalAs(UnmanagedType.LPArray)] LRoverPattern[] lRoverPattern);
        void LRoverIndexSet(uint lRoverIndex);
        void LRoverIndexRead(out uint lRoverIndex);
        void LRoverEventAdd(nint lRoverEvent, out uint lRoverCookie);
        void LRoverEventRemove(uint lRoverCookie);
        void LRoverOptionSet(uint lRoverOption);
        void LRoverOptionRead(out uint lRoverOption);
        void LRoverDefaultSet(LRoverItem lRoverFolder);
        void LRoverFolderSet(LRoverItem lRoverFolder);
        void LRoverFolderRead(out LRoverItem lRoverFolder);
        void LRoverCurrentRead(out LRoverItem lRoverItem);
        void LRoverNameSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverName);
        void LRoverNameRead(out nint lRoverName);
        void LRoverTitleSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverTitle);
        void LRoverAcceptSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverCaption);
        void LRoverLabelSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverLabel);
        void LRoverResultRead(out LRoverItem lRoverItem);
        void LRoverPlaceAdd(LRoverItem lRoverItem, int lRoverPosition);
        void LRoverExtensionSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverExtension);
        void LRoverClose(int lRoverCode);
        void LRoverClientSet(ref Guid lRoverClient);
        void LRoverClientClear();
        void LRoverMaskSet(nint lRoverMask);
    }

    [ComImport]
    [Guid("d57c7288-d4ad-4768-be02-9d969532d960")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    private interface LRoverPickerDialog
    {
        [PreserveSig]
        int LRoverShow(nint lRoverOwner);
        void LRoverPatternSet(uint lRoverCount, [In, MarshalAs(UnmanagedType.LPArray)] LRoverPattern[] lRoverPattern);
        void LRoverIndexSet(uint lRoverIndex);
        void LRoverIndexRead(out uint lRoverIndex);
        void LRoverEventAdd(nint lRoverEvent, out uint lRoverCookie);
        void LRoverEventRemove(uint lRoverCookie);
        void LRoverOptionSet(uint lRoverOption);
        void LRoverOptionRead(out uint lRoverOption);
        void LRoverDefaultSet(LRoverItem lRoverFolder);
        void LRoverFolderSet(LRoverItem lRoverFolder);
        void LRoverFolderRead(out LRoverItem lRoverFolder);
        void LRoverCurrentRead(out LRoverItem lRoverItem);
        void LRoverNameSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverName);
        void LRoverNameRead(out nint lRoverName);
        void LRoverTitleSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverTitle);
        void LRoverAcceptSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverCaption);
        void LRoverLabelSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverLabel);
        void LRoverResultRead(out LRoverItem lRoverItem);
        void LRoverPlaceAdd(LRoverItem lRoverItem, int lRoverPosition);
        void LRoverExtensionSet([MarshalAs(UnmanagedType.LPWStr)] string lRoverExtension);
        void LRoverClose(int lRoverCode);
        void LRoverClientSet(ref Guid lRoverClient);
        void LRoverClientClear();
        void LRoverMaskSet(nint lRoverMask);
        void LRoverResultsRead(out LRoverList lRoverList);
        void LRoverSelectionRead(out LRoverList lRoverList);
    }
}
