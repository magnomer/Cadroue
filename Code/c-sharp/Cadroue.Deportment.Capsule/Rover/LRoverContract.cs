namespace Cadroue.Capsule;

public enum LRoverKind
{
    LRoverKindFile,
    LRoverKindFiles,
    LRoverKindFolder,
    LRoverKindFolders,
    LRoverKindDestination,
}

public sealed record LRoverSheet(
    LRoverKind LRoverSheetKind,
    string LRoverSheetTitle,
    string LRoverSheetPattern,
    string LRoverSheetFolder,
    string LRoverSheetName,
    string LRoverSheetExtension);

public abstract record LRoverAnswer;

public sealed record LRoverSelection(IReadOnlyList<string> LRoverSelectionPaths) : LRoverAnswer;

public sealed record LRoverCancellation : LRoverAnswer;

public sealed record LRoverOwnerAbsence : LRoverAnswer;

public sealed record LRoverRefusal : LRoverAnswer;
