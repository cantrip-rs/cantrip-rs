using System.Globalization;
using Cantrip.Protocol;

namespace Cantrip.Client;

/// <summary>
/// Which permanent a cast, a land play or a cost is by, where two offer the same one: "once each turn" is each As Foretold's
/// own (CR 113.2c), so the rows would read alike and the player could not say whose use is spent.
/// </summary>
public static class Givers
{
    /// <summary>
    /// The givers of <paramref name="option"/> that another option of the same card in the prompt has a rival of instead - a namesake, or one
    /// whose row reads the same under another name (a copy that keeps its own name, a Room with another door unlocked): none, one, or the one
    /// whose permission the cast is by and the one whose cost it pays.
    /// </summary>
    public static IReadOnlyList<ViewHandle> Among(GameClient client, ActionOptionMessage option)
    {
        ArgumentNullException.ThrowIfNull(client);
        ArgumentNullException.ThrowIfNull(option);

        return option.Givers.Count == 0 || client.Prompt?.Prompt is not PriorityPromptMessage priority
            ? []
            : [.. option.Givers.Distinct().Where(giver => priority.Options.Exists(other =>
                other.Kind == option.Kind
                && other.Source == option.Source
                && other.Givers.Exists(another => another != giver
                    && (Namesakes(client, giver, another)
                        || (ReadsAlike(option, other) && !other.Givers.Contains(giver) && !option.Givers.Contains(another))))))];
    }

    /// <summary>The givers <see cref="Among"/> finds, in words: "As Foretold #2, 1 time", or "One with the Multiverse #1, for the cost of One with the Multiverse #2".</summary>
    public static string Words(GameClient client, ActionOptionMessage option, Func<ViewHandle, string> told)
    {
        ArgumentNullException.ThrowIfNull(told);

        return string.Join(", for the cost of ", Among(client, option).Select(told));
    }

    /// <summary>
    /// A permanent told from its namesakes: "As Foretold #2, 1 time", by its order among its controller's on the battlefield and
    /// the counters on it.
    /// </summary>
    public static string Told(GameClient client, ViewHandle giver)
    {
        ArgumentNullException.ThrowIfNull(client);

        if (client.Object(giver) is not { } permanent)
        {
            return string.Empty;
        }

        int before = client.Battlefield().TakeWhile(other => other.Handle != giver)
            .Count(other => other.Controller == permanent.Controller && other.Name == permanent.Name);
        string counters = string.Concat(permanent.Counters.Select(counter => string.Create(CultureInfo.InvariantCulture, $", {counter.Count} {counter.Name}")));
        return string.Create(CultureInfo.InvariantCulture, $"{permanent.Name} #{before + 1}{counters}");
    }

    /// <summary>What a choice among modes says <paramref name="mode"/> is, with the permanent that gives it where another gives the same.</summary>
    public static string Mode(GameClient client, ChooseModesPromptMessage prompt, int mode)
    {
        ArgumentNullException.ThrowIfNull(prompt);

        return mode < prompt.Givers.Count && Told(client, prompt.Givers[mode]) is { Length: > 0 } told
            ? $"{prompt.Modes[mode]} ({told})"
            : prompt.Modes[mode];
    }

    private static bool ReadsAlike(ActionOptionMessage one, ActionOptionMessage other) =>
        one.AbilityIndex == other.AbilityIndex && one.SpellName == other.SpellName && one.Description == other.Description;

    private static bool Namesakes(GameClient client, ViewHandle one, ViewHandle other) =>
        client.Object(one) is { } a && client.Object(other) is { } b && a.Name == b.Name;
}
