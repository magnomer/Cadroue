#nullable enable

using System.Runtime.InteropServices;

namespace Cadroue.Reception;

public enum LSalveVerdict : byte
{
    LSalveAcceptance = 1,
    LSalveReasonAbsence = 2,
    LSalveReasonUnsuitability = 3,
    LSalveUnknownReason = 5,
    LSalveUnloadedReason = 6,
    LSalveReasonBlockage = 7,
    LSalveReasonRunning = 8,
    LSalveReasonOpening = 9,
    LSalveReasonFailure = 10
}

public enum LSalveKind : byte
{
    LSalveKindAbsence = 0,
    LSalveKindContainer = 1,
    LSalveKindTruncation = 2,
    LSalveKindTransport = 3,
    LSalveKindMetadata = 4,
    LSalveKindIndex = 5,
    LSalveKindFraming = 6,
    LSalveKindConfiguration = 7,
    LSalveKindTiming = 8,
    LSalveSecondaryKind = 9,
    LSalveSliceKind = 10,
    LSalveCodedKind = 11
}

public enum LSalveForm : byte
{
    LSalveFormReunion = 0,
    LSalveFormSeparation = 1
}

public enum LSalveBasis : byte
{
    LSalveBasisSource = 0,
    LSalveRepairedBasis = 1
}

public enum LSalveReplyKind : byte
{
    LSalveStageKind = 0,
    LSalveSalvageKind = 1,
    LSalveRefusalKind = 2
}

public enum LSalveResultKind : byte
{
    LSalveUncheckedResult = 0,
    LSalveScanningResult = 1,
    LSalveCleanResult = 2,
    LSalveDefectResult = 3,
    LSalveFailureResult = 4
}

public readonly record struct LSalveReply(
    LSalveVerdict LSalveStanding,
    string LSalveDetail);

public readonly record struct LSalveEditReply(
    LSalveVerdict LSalveEditStanding,
    string LSalveEditDetail);

[StructLayout(LayoutKind.Sequential)]
public unsafe struct LSalveReadView
{
    public LSalveReplyKind lSalveReplyKind;
    public LSalveVerdict lSalveStanding;
    public byte lSalveStageRepair;
    public byte lSalveStagePersistence;
    public byte lSalveStagePresence;
    public byte lSalveSalvageActivation;
    public byte lSalveSalvagePersistence;
    public LSalveForm lSalveSalvageForm;
    public LSalveBasis lSalveSalvageBasis;
    public byte lSalveSalvageAvailability;
    public byte lSalveGuard;
    public byte lSalveScanning;
    public LSalveResultKind lSalveResultKind;
    public LSalveKind lSalveDefectKind;
    public byte lSalveDefectPrefix;
    public double lSalveFraction;
    public LSalveKind* lSalveDefects;
    public nuint lSalveDefectCount;
    public byte* lSalveDetailBytes;
    public nuint lSalveDetailLength;
}

public readonly record struct LSalveReadReply(
    LSalveReplyKind LSalveReplyKind,
    LSalveVerdict LSalveStanding,
    bool LSalveStageRepair,
    bool LSalveStagePersistence,
    bool LSalveStagePresence,
    bool LSalveSalvageActivation,
    bool LSalveSalvagePersistence,
    LSalveForm LSalveSalvageForm,
    LSalveBasis LSalveSalvageBasis,
    bool LSalveSalvageAvailability,
    bool LSalveGuard,
    bool LSalveScanning,
    LSalveResultKind LSalveResultKind,
    LSalveKind LSalveDefectKind,
    bool LSalveDefectPrefix,
    double LSalveFraction,
    LSalveKind[] LSalveDefects,
    string LSalveDetail);
