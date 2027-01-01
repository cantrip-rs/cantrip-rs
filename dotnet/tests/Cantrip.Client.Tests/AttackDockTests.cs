using Cantrip.Client.Presentation;
using Cantrip.Protocol;
using Xunit;

namespace Cantrip.Client.Tests;

/// <summary>
/// What the attackers dock says of a cost to attack (<see cref="AttackDock"/>, CR 508.1h-j): the mana there is for the
/// declaration selected as the host reads that very declaration - its attackers tapped (CR 508.1f), restricted mana that may
/// pay its total counted (CR 106.6) - and, with nothing selected, the prompt's amounts; never a number the host did not say.
/// </summary>
public sealed class AttackDockTests
{
    private static readonly ViewHandle Rosheen = new(1);
    private static readonly ViewHandle Memnite = new(2);

    private static AttackMessage At(ViewHandle attacker) => new() { Attacker = attacker, TargetPlayer = 2 };

    /// <summary>
    /// Rosheen Meanderer and Memnite under Sphere of Safety with one enchantment: each attack costs {X} = {1} (CR 107.3c), and
    /// the only mana is Rosheen's four, "only on costs that contain {X}" - none unrestricted.
    /// </summary>
    private static DeclareAttackersPromptMessage Sphere() => new()
    {
        Player = 1,
        Eligible = [Rosheen, Memnite],
        AttackablePlayers = [2],
        Costs =
        [
            new AttackCostMessage { Attacker = Rosheen, TargetPlayer = 2, Cost = "{1}", ManaValue = 1, Generic = 1, ContainsX = true },
            new AttackCostMessage { Attacker = Memnite, TargetPlayer = 2, Cost = "{1}", ManaValue = 1, Generic = 1, ContainsX = true },
        ],
        CanPay = 0,
        CanPayCosts = 0,
        CanPayXCosts = 4,
    };

    private static string Note(DeclareAttackersPromptMessage prompt, List<AttackMessage> declared, AttackVerdictView? verdict) =>
        AttackDock.CostNote(new GameClient(new FixtureTransport([])), prompt, declared, verdict, seat => $"Bot{seat}");

    [Fact]
    public void With_nothing_selected_restricted_mana_that_may_pay_every_total_is_counted()
    {
        // The unrestricted CanPay alone said "up to 0 mana" for an attack Rosheen's mana pays (#3836).
        Assert.Equal("  ·  attacking Bot2 costs {1} a creature (you can make up to 4 mana)", Note(Sphere(), [], null));
    }

    [Fact]
    public void A_seat_that_only_chooses_who_attacks_is_told_the_cost_and_no_mana_as_another_player_pays()
    {
        DeclareAttackersPromptMessage prompt = Sphere();
        prompt.OnlyWho = true;
        Assert.Equal("  ·  attacking Bot2 costs {1} a creature", Note(prompt, [], null));
        Assert.Equal("  ·  costs {1} to attack", Note(prompt, [At(Memnite)], new AttackVerdictView { Cost = "{1}", CanPayCosts = 0, CanPayXCosts = 4 }));
    }

    [Fact]
    public void With_nothing_selected_and_no_x_the_amount_for_a_total_without_x_is_said()
    {
        DeclareAttackersPromptMessage prompt = Sphere();
        prompt.Costs.ForEach(cost => cost.ContainsX = false);
        Assert.Equal(" (you can make up to 0 mana)", AttackDock.PromptMana(prompt));
    }

    [Fact]
    public void With_nothing_selected_and_some_costs_with_x_both_amounts_are_said()
    {
        DeclareAttackersPromptMessage prompt = Sphere();
        prompt.Costs[1].ContainsX = false;
        Assert.Equal(" (you can make up to 0 mana, or 4 for a total with an {X} in it)", AttackDock.PromptMana(prompt));

        prompt.CanPayCosts = 4;
        Assert.Equal(" (you can make up to 4 mana)", AttackDock.PromptMana(prompt));
    }

    [Fact]
    public void Mana_the_prompt_could_not_count_is_unknown()
    {
        DeclareAttackersPromptMessage prompt = Sphere();
        prompt.CanPayCosts = -1;
        prompt.CanPayXCosts = -1;
        Assert.Equal(" (the mana you can make is unknown)", AttackDock.PromptMana(prompt));
    }

    [Fact]
    public void Nothing_is_said_of_mana_where_no_attack_costs_mana()
    {
        DeclareAttackersPromptMessage prompt = Sphere();
        prompt.Costs.ForEach(cost => (cost.Cost, cost.ManaValue, cost.Generic, cost.Nonmana) = (string.Empty, 0, 0, "sacrifice a land"));
        Assert.Equal(string.Empty, AttackDock.PromptMana(prompt));
        Assert.Equal("  ·  attacking Bot2: sacrifice a land for each creature", Note(prompt, [], null));
    }

    /// <summary>Memnite selected: the host's reading of that declaration, its total with {X}, says four.</summary>
    [Fact]
    public void A_selected_declaration_says_the_hosts_amount_for_it()
    {
        var verdict = new AttackVerdictView { Complete = true, Cost = "{1}", Payable = true, CanPayCosts = 0, CanPayXCosts = 4 };
        Assert.Equal("  ·  costs {1} to attack (you can make up to 4 mana for it)", Note(Sphere(), [At(Memnite)], verdict));
    }

    /// <summary>
    /// Rosheen selected too: attacking taps her, so the host reads none of her mana for that declaration - less than the
    /// prompt's four - and says it can't be paid.
    /// </summary>
    [Fact]
    public void Attacking_with_the_mana_creature_says_less_and_that_it_cannot_be_paid()
    {
        var verdict = new AttackVerdictView { Complete = true, Cost = "{2}", Payable = false, CanPayCosts = 0, CanPayXCosts = 0 };
        Assert.Equal(
            "  ·  costs {2} to attack (you can make up to 0 mana for it, which can't pay it)",
            Note(Sphere(), [At(Rosheen), At(Memnite)], verdict));
    }

    [Fact]
    public void Nothing_is_said_of_mana_while_the_hosts_verdict_is_on_its_way()
    {
        Assert.Equal("  ·  costs {1} to attack", Note(Sphere(), [At(Memnite)], null));
    }

    [Fact]
    public void A_declaration_the_host_could_not_judge_says_its_mana_is_unknown()
    {
        var verdict = new AttackVerdictView { Complete = true, Cost = "{1}", Unjudged = true };
        Assert.Equal("  ·  costs {1} to attack (the mana you can make for it is unknown)", Note(Sphere(), [At(Memnite)], verdict));
    }

    [Fact]
    public void An_amount_the_host_could_not_count_says_only_whether_it_is_paid()
    {
        var verdict = new AttackVerdictView { Complete = true, Cost = "{1}", Payable = true, CanPayCosts = -1, CanPayXCosts = -1 };
        Assert.Equal(" (you can pay it)", AttackDock.DeclarationMana(Sphere(), [At(Memnite)], verdict));
        verdict.Payable = false;
        Assert.Equal(" (you can't pay it)", AttackDock.DeclarationMana(Sphere(), [At(Memnite)], verdict));
    }

    [Fact]
    public void A_total_without_x_reads_the_amount_without_x()
    {
        DeclareAttackersPromptMessage prompt = Sphere();
        prompt.Costs.ForEach(cost => cost.ContainsX = false);
        var verdict = new AttackVerdictView { Complete = true, Cost = "{1}", Payable = false, CanPayCosts = 0, CanPayXCosts = 4 };
        Assert.Equal(" (you can make up to 0 mana for it, which can't pay it)", AttackDock.DeclarationMana(prompt, [At(Memnite)], verdict));
    }
}
