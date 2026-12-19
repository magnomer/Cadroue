namespace Cadroue.Capsule;

internal sealed class LSpindleSlot
{
    internal LSpindleHost? LSpindleSlotHost { get; set; }
    internal long LSpindleSlotTicket { get; set; }
    internal IntPtr LSpindleSlotTarget { get; set; }
    internal string LSpindleSlotLibrary { get; set; } = string.Empty;
    internal long LSpindleSlotGeneration { get; set; }
    internal int LSpindleSlotToken { get; set; }
    internal Task<bool> LSpindleSlotTail { get; set; } = Task.FromResult(false);
}
