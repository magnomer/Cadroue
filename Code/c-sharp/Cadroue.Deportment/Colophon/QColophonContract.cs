namespace Cadroue.Deportment;

public sealed record QColophonDetail(
    string QColophonVersion,
    string? QColophonProject,
    string? QColophonNotice);

public sealed record QColophonCredit(
    string QColophonCreditName,
    string QColophonCreditAddress);
