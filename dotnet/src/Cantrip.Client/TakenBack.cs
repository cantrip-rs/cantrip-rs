using System.Runtime.CompilerServices;
using Cantrip.Protocol;

namespace Cantrip.Client;

/// <summary>
/// An action a seat took at priority that came straight back (CR 733.1), for a seat a bot answers: remembering it, so the
/// seat does not take it again until something has happened.
/// <para>
/// The engine offers every action it cannot rule out paying for (CR 601.2a, 602.2), and that offer is not exhaustive: what
/// some mana abilities' own effects could add to a graveyard, a hand or a life total is not worked out ahead of a payment
/// (Battlefield Forge's damage, Ancient Tomb's, a Talisman's, Gemstone Mine's last-counter sacrifice), so an escape with too
/// few other cards beside one of them is offered all the same. Announced, it is taken back as it is paid (CR 601.2h, 733.1),
/// and the seat is asked the same priority again with the same action on it and nothing told (no event of a run given up
/// reaches anyone, <c>docs/host-protocol.md</c>). A seat that took it again would go round until <see cref="LoopGuard"/>
/// stepped in, thousands of answers later (issue #3320). <see cref="ActionOptionMessage.Affordable"/> is no help: it is true
/// of every action offered.
/// </para>
/// <para>
/// So once a seat that took an action is asked priority again in the same turn and step with nothing told since
/// (<see cref="GameClient.EventSequence"/> where it was), the action is not taken again until something is told: a land
/// played, a mana ability activated, a spell resolved - anything that might make it payable. Each event allows one more try,
/// so the seat never takes the same action back twice over one position.
/// </para>
/// </summary>
public static class TakenBack
{
    private static readonly ConditionalWeakTable<GameClient, Seat> Seats = new();

    /// <summary>Notes the action a seat takes at priority.</summary>
    public static void Taking(GameClient client, ActionOptionMessage option)
    {
        ArgumentNullException.ThrowIfNull(client);
        ArgumentNullException.ThrowIfNull(option);

        Seat seat = Seats.GetValue(client, _ => new Seat());
        seat.Sync(Where(client));
        seat.Taken = Key(client, option);
    }

    /// <summary>
    /// Whether <paramref name="option"/>, offered at the priority this seat is asked now, is one it took at this same
    /// position and had taken back, nothing having been told since.
    /// </summary>
    public static bool Refused(GameClient client, ActionOptionMessage option)
    {
        ArgumentNullException.ThrowIfNull(client);
        ArgumentNullException.ThrowIfNull(option);

        if (!Seats.TryGetValue(client, out Seat? seat))
        {
            return false;
        }

        seat.Sync(Where(client));
        return seat.Refused.Contains(Key(client, option));
    }

    /// <summary>Where the seat is: the turn, the step and how far through the log it has been told.</summary>
    private static (int Turn, TurnStepView Step, long Told) Where(GameClient client) =>
        (client.View?.Turn ?? 0, client.View?.Step ?? default, client.EventSequence);

    /// <summary>
    /// What tells an offered action from the others of its question across the questions asked again: its kind, source,
    /// ability index and description (an <see cref="ActionOptionMessage.OptionId"/> means nothing outside its own question),
    /// with the most X the seat announces now (<see cref="XCosts.Most"/>): a payment for an X given up lowers it, and the
    /// same action taken for a lesser X is another try, of which there are at most as many as the X first announced.
    /// </summary>
    private static string Key(GameClient client, ActionOptionMessage option) =>
        $"{option.Kind}/{option.Source.Value}/{option.AbilityIndex}/{option.Description}/{XCosts.Most(client)}";

    /// <summary>What one seat took at priority, and what came back, at the position it is at.</summary>
    private sealed class Seat
    {
        private (int Turn, TurnStepView Step, long Told) _at;

        /// <summary>The action taken at <see cref="_at"/> and not yet seen back, or null.</summary>
        public string? Taken { get; set; }

        /// <summary>The actions taken at <see cref="_at"/> that came back.</summary>
        public HashSet<string> Refused { get; } = new(StringComparer.Ordinal);

        /// <summary>
        /// Brings the seat to <paramref name="now"/>, at a priority it is asked: the action taken came back if nothing
        /// has been told since it was taken, and anything told lets every action be tried again.
        /// </summary>
        public void Sync((int Turn, TurnStepView Step, long Told) now)
        {
            if (now != _at)
            {
                _at = now;
                Taken = null;
                Refused.Clear();
                return;
            }

            if (Taken is { } taken)
            {
                Refused.Add(taken);
                Taken = null;
            }
        }
    }
}
