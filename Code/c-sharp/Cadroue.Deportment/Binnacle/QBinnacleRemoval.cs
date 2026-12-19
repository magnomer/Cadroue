using Cadroue.Reception;

namespace Cadroue.Deportment;

internal static class QBinnacleRemoval
{
    internal static string QBinnacleRemovalFormat(LForemanGateAnswer qBinnacleAnswer,
        Func<string, string> qBinnaclePhrase)
    {
        string qBinnacleDetail = (qBinnacleAnswer.LForemanHold, qBinnacleAnswer.LForemanBlockage) switch
        {
            (0, _) => string.Format(qBinnaclePhrase("Console.Remove.Blocked"), qBinnacleAnswer.LForemanBlockage),
            (_, 0) => string.Format(qBinnaclePhrase("Console.Remove.Held"), qBinnacleAnswer.LForemanHold),
            _ => string.Format(qBinnaclePhrase("Console.Remove.HeldAndBlocked"),
                qBinnacleAnswer.LForemanHold, qBinnacleAnswer.LForemanBlockage),
        };
        return string.Format(qBinnaclePhrase("Console.Remove.Partial"),
            qBinnacleAnswer.LForemanDeletion, qBinnacleAnswer.LForemanTotal, qBinnacleDetail);
    }
}
