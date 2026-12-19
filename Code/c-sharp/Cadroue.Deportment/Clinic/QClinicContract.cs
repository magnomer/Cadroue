namespace Cadroue.Deportment;

public sealed record QClinicStage(string QClinicStageKey, string QClinicStageLabel);

public sealed record QClinicCaption(
    string QClinicHeaderTitle = "",
    string QClinicEmptyNotice = "",
    string QClinicResultHeader = "",
    string QClinicModeLabel = "",
    string QClinicBasisLabel = "",
    string QClinicMinimizeHint = "",
    string QClinicMaximizeHint = "",
    string QClinicRejoinLabel = "",
    string QClinicRejoinHint = "",
    string QClinicSeparateLabel = "",
    string QClinicSeparateHint = "",
    string QClinicSourceLabel = "",
    string QClinicSourceHint = "",
    string QClinicFixedLabel = "",
    string QClinicFixedHint = "");
