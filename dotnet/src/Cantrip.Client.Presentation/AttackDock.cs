using Cantrip.Protocol;

namespace Cantrip.Client.Presentation;

/// <summary>
/// What the attackers dock's line says a cost to attack is (CR 508.1d, 508.1h-j): the total of the attack chosen so far and
/// the mana the player has for it; with nothing chosen, what attacking each defender costs a creature and the mana there is.
/// A note only: a person's declaration is never trimmed or held back by it.
/// </summary>
public static class AttackDock
{
    /// <summary>The note's separator from what comes before it on the dock's line.</summary>
    private const string Dot = "  ·  ";

    /// <summary>
    /// The cost note that ends the dock's line, empty where nothing costs anything to attack. The mana there is for it is left
    /// out for a seat that only chooses who attacks for another player, who pays (<see cref="DeclareAttackersPromptMessage.OnlyWho"/>).
    /// </summary>
    /// <param name="declared">The attacks chosen so far.</param>
    /// <param name="verdict">The host's verdict on <paramref name="declared"/>, null while it is on its way.</param>
    /// <param name="seatName">A seat's name as the page writes it.</param>
    public static string CostNote(
        GameClient client,
        DeclareAttackersPromptMessage prompt,
        IReadOnlyList<AttackMessage> declared,
        AttackVerdictView? verdict,
        Func<int, string> seatName)
    {
        ArgumentNullException.ThrowIfNull(client);
        ArgumentNullException.ThrowIfNull(prompt);
        ArgumentNullException.ThrowIfNull(declared);
        ArgumentNullException.ThrowIfNull(seatName);

        if (prompt.Costs.Count == 0)
        {
            return string.Empty;
        }

        // What the attack chosen so far costs in all, its mana and the permanents it sacrifices (Flooded Woodlands), as the
        // host's verdict adds them up.
        string mana = verdict?.Cost ?? prompt.TotalCostText(declared);
        string nonmana = verdict?.Nonmana ?? prompt.TotalNonmanaText(declared);
        if (mana.Length > 0 || nonmana.Length > 0)
        {
            string have = mana.Length > 0 && !prompt.OnlyWho ? DeclarationMana(prompt, declared, verdict) : string.Empty;
            return nonmana.Length > 0
                ? $"{Dot}to attack, {AttackCostWords.Pay(mana, nonmana)}{have}"
                : $"{Dot}costs {AttackCostWords.Of(mana, nonmana)} to attack{have}";
        }

        // Each defender whose attack costs something, by what one creature attacking it costs: every cost it has, each with
        // the creatures it is theirs where not every creature that may attack pays it (Flooded Woodlands' green ones).
        List<string> each = [];
        foreach (IGrouping<(int, int), AttackCostMessage> defender in prompt.Costs.GroupBy(c => (c.TargetPlayer, c.TargetPermanent.Value)))
        {
            AttackCostMessage first = defender.First();
            string whom = first.TargetPermanent.IsNone
                ? seatName(first.TargetPlayer)
                : client.Object(first.TargetPermanent)?.Name ?? "a permanent";
            int attackers = prompt.Eligible.Count(creature => prompt.AttacksFor(creature).Exists(attack =>
                attack.TargetPermanent == first.TargetPermanent && (!first.TargetPermanent.IsNone || attack.TargetPlayer == first.TargetPlayer)));
            foreach (IGrouping<string, AttackCostMessage> words in defender.GroupBy(c => c.Words()))
            {
                string who = words.Count() == attackers
                    ? "a creature"
                    : "for " + string.Join(", ", words.Select(c => client.Object(c.Attacker)?.Name ?? "a creature").Distinct());
                each.Add(words.First().Nonmana.Length == 0 ? $"attacking {whom} costs {words.Key} {who}" : $"attacking {whom}: {words.Key} {(who == "a creature" ? "for each creature" : who)}");
            }
        }

        return $"{Dot}{string.Join(", ", each)}{(prompt.OnlyWho ? string.Empty : PromptMana(prompt))}";
    }

    /// <summary>
    /// The mana there is for the total of <paramref name="declared"/>, which costs mana: the host's reading of that very
    /// declaration (<see cref="AttackVerdictView.CanPayCosts"/>, <see cref="AttackVerdictView.CanPayXCosts"/>), made with its
    /// attackers that attacking taps tapped (CR 508.1f) and the restricted mana that may pay its total counted (CR 106.6) -
    /// so a creature whose mana it would spend is not counted for an attack that taps it. Nothing while the verdict is on its
    /// way, and "unknown" where the host could not judge it.
    /// </summary>
    public static string DeclarationMana(DeclareAttackersPromptMessage prompt, IReadOnlyList<AttackMessage> declared, AttackVerdictView? verdict)
    {
        ArgumentNullException.ThrowIfNull(prompt);
        ArgumentNullException.ThrowIfNull(declared);

        if (verdict is null)
        {
            return string.Empty;
        }

        if (verdict.Unjudged)
        {
            return " (the mana you can make for it is unknown)";
        }

        // Any attack whose cost contains {X} makes the whole total contain it (CR 508.1h).
        int most = declared.Any(attack => prompt.CostOf(attack)?.ContainsX ?? false) ? verdict.CanPayXCosts : verdict.CanPayCosts;
        return (most, verdict.Payable) switch
        {
            ( < 0, true) => " (you can pay it)",
            ( < 0, false) => " (you can't pay it)",
            (_, true) => $" (you can make up to {most} mana for it)",
            (_, false) => $" (you can make up to {most} mana for it, which can't pay it)",
        };
    }

    /// <summary>
    /// The mana there is before anything attacks, with nothing chosen (<see cref="DeclareAttackersPromptMessage.CanPayCosts"/>,
    /// <see cref="DeclareAttackersPromptMessage.CanPayXCosts"/>): restricted mana that may pay a total counted (CR 106.6), for
    /// a total with {X} in it where every cost of mana has one, both amounts where some have one and they differ. Nothing
    /// where no attack costs mana, and "unknown" where the host could not count it.
    /// </summary>
    public static string PromptMana(DeclareAttackersPromptMessage prompt)
    {
        ArgumentNullException.ThrowIfNull(prompt);

        List<AttackCostMessage> mana = prompt.Costs.FindAll(cost => cost.Cost.Length > 0);
        if (mana.Count == 0)
        {
            return string.Empty;
        }

        bool someX = mana.Exists(cost => cost.ContainsX);
        bool allX = mana.TrueForAll(cost => cost.ContainsX);
        int without = prompt.CanPayCosts;
        int with = prompt.CanPayXCosts;
        if (!someX || allX || without == with)
        {
            int most = allX ? with : without;
            return most < 0 ? " (the mana you can make is unknown)" : $" (you can make up to {most} mana)";
        }

        return without < 0 || with < 0
            ? " (the mana you can make is unknown)"
            : $" (you can make up to {without} mana, or {with} for a total with an {{X}} in it)";
    }
}
