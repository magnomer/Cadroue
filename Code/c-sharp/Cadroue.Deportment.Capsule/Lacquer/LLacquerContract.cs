namespace Cadroue.Capsule;

public sealed record LLacquerCaption(
    LLacquerCorner LLacquerCaptionCorner, byte LLacquerCaptionRed, byte LLacquerCaptionGreen, byte LLacquerCaptionBlue);

public enum LLacquerCorner
{
    LLacquerCornerSquare,
    LLacquerCornerRounding,
    LLacquerCornerSoftening,
}

public sealed record LLacquerAnswer(LLacquerMessage LLacquerAnswerMessage, int LLacquerAnswerResult);

public enum LLacquerMessage
{
    LLacquerMessageErasure,
}

public enum LLacquerRuling
{
    LLacquerRulingAdoption,
    LLacquerRulingAttachment,
    LLacquerRulingPresence,
    LLacquerRulingDetachment,
    LLacquerRulingVacancy,
    LLacquerRulingPrematurity,
    LLacquerRulingAbsence,
    LLacquerRulingRefusal,
}

public sealed record LLacquerSource(Func<IntPtr, int, int, int> LLacquerSourceWriter);
