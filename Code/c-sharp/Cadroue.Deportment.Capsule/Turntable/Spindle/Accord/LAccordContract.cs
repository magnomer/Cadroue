namespace Cadroue.Capsule;

internal sealed record LAccordOpening(
    long LAccordOpeningTicket,
    bool LAccordOpeningPresence,
    string? LAccordOpeningMessage);

internal sealed record LAccordAnswer(
    bool LAccordAnswerPresence,
    int LAccordAnswerResult,
    double LAccordAnswerNumber);
