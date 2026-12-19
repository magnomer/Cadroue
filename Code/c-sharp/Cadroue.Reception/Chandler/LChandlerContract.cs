#nullable enable

namespace Cadroue.Reception;

public enum LChandlerMode : byte
{
    LChandlerFlyleafMode = 0,
    LChandlerSystemMode = 1
}

public enum LChandlerVerdict : byte
{
    LChandlerAcceptance = 1,
    LChandlerRefusalDependency = 2,
    LChandlerRefusalTransfer = 3,
    LChandlerRefusalAsset = 4,
    LChandlerRefusalShader = 5,
    LChandlerRefusalLibrary = 6,
    LChandlerRefusalOccupancy = 7,
    LChandlerRefusalCancellation = 8,
    LChandlerRefusalMode = 9
}

public enum LChandlerNoticeKind : byte
{
    LChandlerNoticeRatio = 1,
    LChandlerNoticeCompletion = 2,
    LChandlerNoticeFailure = 3
}

public readonly record struct LChandlerStatus(
    bool LChandlerInstalledFlag,
    bool LChandlerRunningFlag,
    double LChandlerRatio,
    bool LChandlerLibraryPresence,
    string LChandlerLibraryFolder);

public readonly record struct LChandlerStatusReply(
    bool LChandlerPresence,
    LChandlerStatus LChandlerStatus);

public readonly record struct LChandlerFolderReply(
    LChandlerVerdict LChandlerVerdict,
    string LChandlerDetail,
    string LChandlerFolder);

public readonly record struct LChandlerReply(
    LChandlerVerdict LChandlerVerdict,
    string LChandlerDetail);

public readonly record struct LChandlerNotice(
    LChandlerMode LChandlerMode,
    LChandlerNoticeKind LChandlerNoticeKind,
    double LChandlerRatio,
    bool LChandlerInstalledFlag,
    bool LChandlerLibraryPresence,
    string LChandlerLibraryFolder,
    string LChandlerDetail);
