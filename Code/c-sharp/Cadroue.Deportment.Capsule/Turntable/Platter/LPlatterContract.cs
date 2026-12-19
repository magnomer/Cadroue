using FlyleafLib.Controls.WPF;
using FlyleafLib.MediaPlayer;

namespace Cadroue.Capsule;

internal sealed class LPlatterSlot
{
    internal FlyleafHost? LPlatterSlotHost { get; set; }
    internal SynchronizationContext? LPlatterSlotContext { get; set; }
    internal Player? LPlatterSlotPlayer { get; set; }
    internal long LPlatterSlotGeneration { get; set; }
    internal Task LPlatterSlotTail { get; set; } = Task.CompletedTask;
}
