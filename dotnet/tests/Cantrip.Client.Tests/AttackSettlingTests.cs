using Cantrip.Client.Presentation;
using Cantrip.Protocol;
using Xunit;

namespace Cantrip.Client.Tests;

/// <summary>
/// A declaration of attackers is settled with the host before it is sent (<see cref="GameClient.Answer"/>), as blocks are:
/// checked (<see cref="CheckAttacksMessage"/>), sent once the host calls it legal, and mended from what the host says may be
/// added - so a client that declares without counting CR 508.1d's requirements still declares what the rules take; and a
/// question whose check the host refused is answered with the engine's own declaration rather than the same proposal again.
/// </summary>
public sealed class AttackSettlingTests
{
    private static ViewHandle H(int value) => new(value);

    private static AttackMessage At(int attacker, int seat) => new() { Attacker = H(attacker), TargetPlayer = seat };

    /// <summary>A transport whose host judges every check as the gallery's stand-in does, or refuses them all.</summary>
    private sealed class Judging(DeclareAttackersPromptMessage prompt, ErrorCode? refuse = null) : IGameTransport
    {
        public Queue<ServerMessage> Inbound { get; } = [];

        public List<ClientMessage> Sent { get; } = [];

        public bool IsConnected => true;

        public void Send(ClientMessage message)
        {
            Sent.Add(message);
            if (message is CheckAttacksMessage check)
            {
                Inbound.Enqueue(refuse is { } code
                    ? new ErrorMessage { Code = code, Detail = "refused", RequestId = check.RequestId }
                    : new AttacksVerdictMessage { RequestId = check.RequestId, Attacks = check.Attacks, Verdict = FixtureTransport.StandInAttackVerdict(prompt, check.Attacks) });
            }
        }

        public IReadOnlyList<ServerMessage> Receive()
        {
            List<ServerMessage> messages = [.. Inbound];
            Inbound.Clear();
            return messages;
        }

        public void Dispose()
        {
        }
    }

    /// <summary>
    /// Creature 1 goaded by seat 2 and told to attack seat 2 this combat, in a game of three (seats 2 and 3 to attack): attacking
    /// either seat obeys two of its three requirements; not attacking obeys none.
    /// </summary>
    private static DeclareAttackersPromptMessage Goaded() => FixtureTransport.JudgeAttackers(new DeclareAttackersPromptMessage
    {
        Player = 1,
        Eligible = [H(1), H(4)],
        AttackablePlayers = [2, 3],
        Requirements =
        [
            new AttackRequirementMessage { Attacker = H(1) },
            new AttackRequirementMessage { Attacker = H(1), OtherThan = 2 },
            new AttackRequirementMessage { Attacker = H(1), TargetPlayer = 2 },
        ],
    });

    private static (GameClient Client, Judging Transport) Asked(DeclareAttackersPromptMessage prompt, ErrorCode? refuse = null)
    {
        var transport = new Judging(prompt, refuse);
        var client = new GameClient(transport);
        transport.Inbound.Enqueue(new PromptMessage { RequestId = 5, Prompt = prompt });
        client.Pump();
        return (client, transport);
    }

    private static List<(int, int)>? Answered(Judging transport) =>
        transport.Sent.OfType<AnswerMessage>().LastOrDefault()?.Answer is AttackersDeclaredAnswer declared
            ? [.. declared.Attacks.Select(attack => (attack.Attacker.Value, attack.TargetPlayer))]
            : null;

    [Fact]
    public void The_stand_in_counts_the_requirements_as_the_rules_do()
    {
        DeclareAttackersPromptMessage prompt = Goaded();
        Assert.Equal(2, prompt.MostRequirements);
        Assert.False(prompt.Verdict.Complete);
        Assert.True(FixtureTransport.StandInAttackVerdict(prompt, [At(1, 2)]).Complete);
        Assert.True(FixtureTransport.StandInAttackVerdict(prompt, [At(1, 3)]).Complete);
    }

    [Fact]
    public void Either_seat_is_sent_once_checked()
    {
        (GameClient client, Judging transport) = Asked(Goaded());
        client.Answer(new AttackersDeclaredAnswer { Attacks = [At(1, 3)] });
        Assert.True(client.IsSettling);
        client.Pump();
        Assert.Equal([(1, 3)], Answered(transport));
    }

    [Fact]
    public void Leaving_the_goaded_creature_home_is_mended_keeping_the_attacks_meant()
    {
        (GameClient client, Judging transport) = Asked(Goaded());
        client.Answer(new AttackersDeclaredAnswer { Attacks = [At(4, 3)] });
        for (int i = 0; i < 10 && client.IsSettling; i++)
        {
            client.Pump();
        }

        Assert.False(client.IsSettling);
        List<(int, int)> sent = Answered(transport)!;
        Assert.Contains((4, 3), sent);
        Assert.Contains(sent, attack => attack.Item1 == 1);
        Assert.NotEmpty(client.Mends);
    }

    /// <summary>
    /// A seat whose check is refused is asked again, and if it proposes the same again it is not checked a second time: the
    /// engine's own declaration goes, so an automatic seat cannot go round forever.
    /// </summary>
    [Fact]
    public void A_question_whose_check_was_refused_is_answered_with_the_engines_declaration_the_second_time()
    {
        (GameClient client, Judging transport) = Asked(Goaded(), ErrorCode.UnknownHandle);
        client.Answer(new AttackersDeclaredAnswer { Attacks = [At(4, 3)] });
        client.Pump();
        Assert.Null(Answered(transport));
        Assert.Equal(5, client.Prompt?.RequestId);

        client.Answer(new AttackersDeclaredAnswer { Attacks = [At(4, 3)] });
        Assert.Equal([(1, 2)], Answered(transport));
        Assert.Single(transport.Sent.OfType<CheckAttacksMessage>());
    }

    /// <summary>
    /// A host that judges every declaration legal and says its mana total could be paid only where at most <c>most</c>
    /// attacks cost mana - as the mana a declaration has falls with each attacker attacking taps (CR 508.1f): Supportive
    /// Parents' "tap two untapped creatures", with two Memnites attacking.
    /// </summary>
    private sealed class Paying(int most, bool unjudged = false) : IGameTransport
    {
        public Queue<ServerMessage> Inbound { get; } = [];

        public List<ClientMessage> Sent { get; } = [];

        public bool IsConnected => true;

        public void Send(ClientMessage message)
        {
            Sent.Add(message);
            if (message is CheckAttacksMessage check)
            {
                Inbound.Enqueue(new AttacksVerdictMessage
                {
                    RequestId = check.RequestId,
                    Attacks = check.Attacks,
                    Verdict = new AttackVerdictView
                    {
                        Complete = true,
                        Cost = check.Attacks.Count == 0 ? string.Empty : $"{{{check.Attacks.Count}}}",
                        Payable = !unjudged && check.Attacks.Count <= most,
                        Unjudged = unjudged && check.Attacks.Count > 0,
                        CanPayCosts = unjudged ? 0 : most,
                        CanPayXCosts = unjudged ? 0 : most,
                    },
                });
            }
        }

        public IReadOnlyList<ServerMessage> Receive()
        {
            List<ServerMessage> messages = [.. Inbound];
            Inbound.Clear();
            return messages;
        }

        public void Dispose()
        {
        }
    }

    /// <summary>Three creatures, each {1} to attack seat 2 (Sphere of Safety's {X}), with 2 mana before anything attacks.</summary>
    private static DeclareAttackersPromptMessage Taxed() => new()
    {
        Player = 1,
        Eligible = [H(1), H(2), H(3)],
        AttackablePlayers = [2],
        Costs = [.. new[] { 1, 2, 3 }.Select(attacker => new AttackCostMessage { Attacker = H(attacker), TargetPlayer = 2, Cost = "{1}", ManaValue = 1, Generic = 1, ContainsX = true })],
        CanPay = 2,
        CanPayCosts = 2,
        CanPayXCosts = 2,
        Verdict = new AttackVerdictView { Complete = true, Payable = true, Addable = [At(1, 2), At(2, 2), At(3, 2)] },
    };

    /// <summary>
    /// A seat that keeps its attacks within its mana (<see cref="AttackCosts.Within(GameClient, DeclareAttackersPromptMessage,
    /// List{AttackMessage})"/>) sends only a declaration the host has judged payable: everything trimmed to the 2 there is
    /// before anything attacks, two attacks, judged unpayable once their attackers are tapped, give up one, and the one left
    /// is judged payable and sent - the only answer sent.
    /// </summary>
    [Fact]
    public void A_seat_within_its_mana_sends_only_a_declaration_the_host_judged_payable()
    {
        DeclareAttackersPromptMessage prompt = Taxed();
        var transport = new Paying(most: 1);
        var client = new GameClient(transport);
        transport.Inbound.Enqueue(new PromptMessage { RequestId = 5, Prompt = prompt });
        client.Pump();

        List<AttackMessage> kept = AttackCosts.Within(client, prompt, [At(1, 2), At(2, 2), At(3, 2)]);
        Assert.Equal(2, kept.Count);
        client.Answer(new AttackersDeclaredAnswer { Attacks = kept });
        for (int i = 0; i < 10 && client.IsSettling; i++)
        {
            client.Pump();
        }

        Assert.False(client.IsSettling);
        Assert.Single(transport.Sent.OfType<AnswerMessage>());
        List<(int, int)> sent = [.. ((AttackersDeclaredAnswer)transport.Sent.OfType<AnswerMessage>().Single().Answer).Attacks.Select(attack => (attack.Attacker.Value, attack.TargetPlayer))];
        Assert.Single(sent);
        Assert.Equal([2, 1], transport.Sent.OfType<CheckAttacksMessage>().Select(check => check.Attacks.Count));
    }

    /// <summary>
    /// A declaration whose payment the host could not judge (<see cref="AttackVerdictView.Unjudged"/>: a mana ability's yield
    /// not known) is neither trimmed nor claimed payable: it goes as the seat proposed it, as it did before any was judged.
    /// </summary>
    [Fact]
    public void A_declaration_the_host_could_not_judge_goes_as_it_was_proposed()
    {
        DeclareAttackersPromptMessage prompt = Taxed();
        prompt.CanPayCosts = -1;
        prompt.CanPayXCosts = -1;
        var transport = new Paying(most: 0, unjudged: true);
        var client = new GameClient(transport);
        transport.Inbound.Enqueue(new PromptMessage { RequestId = 5, Prompt = prompt });
        client.Pump();

        List<AttackMessage> kept = AttackCosts.Within(client, prompt, [At(1, 2), At(2, 2)]);
        client.Answer(new AttackersDeclaredAnswer { Attacks = kept });
        for (int i = 0; i < 10 && client.IsSettling; i++)
        {
            client.Pump();
        }

        var declared = (AttackersDeclaredAnswer)transport.Sent.OfType<AnswerMessage>().Single().Answer;
        Assert.Equal([(1, 2), (2, 2)], declared.Attacks.Select(attack => (attack.Attacker.Value, attack.TargetPlayer)));
        Assert.Single(transport.Sent.OfType<CheckAttacksMessage>());
    }

    /// <summary>
    /// A declaration that costs mana is judged by the host even where nothing is required and its legality is known without
    /// asking (<see cref="AttackVerdictView.Free"/>): only the host says how much mana there is for it with its attackers
    /// tapped (CR 508.1f), which the attackers dock tells a person (<see cref="AttackDock"/>, #3836). One that costs none is
    /// still known without asking.
    /// </summary>
    [Fact]
    public void A_declaration_that_costs_mana_is_judged_by_the_host_for_the_mana_it_has()
    {
        DeclareAttackersPromptMessage prompt = Taxed();
        prompt.Verdict.Free = true;
        var transport = new Paying(most: 1);
        var client = new GameClient(transport);
        transport.Inbound.Enqueue(new PromptMessage { RequestId = 5, Prompt = prompt });
        client.Pump();

        Assert.Null(client.AttackVerdict([At(1, 2)]));
        client.CheckAttacks([At(1, 2)]);
        client.Pump();
        AttackVerdictView verdict = client.AttackVerdict([At(1, 2)])!;
        Assert.True(verdict.Payable);
        Assert.Equal(1, verdict.CanPayXCosts);
        Assert.Equal(" (you can make up to 1 mana for it)", AttackDock.DeclarationMana(prompt, [At(1, 2)], verdict));

        prompt.Costs.Clear();
        Assert.NotNull(client.AttackVerdict([At(2, 2)]));
    }

    /// <summary>A person's declaration is never trimmed: one the host judges legal goes as it was made, payable or not.</summary>
    [Fact]
    public void A_declaration_not_kept_within_the_mana_goes_as_it_was_made()
    {
        var transport = new Paying(most: 1);
        var client = new GameClient(transport);
        transport.Inbound.Enqueue(new PromptMessage { RequestId = 5, Prompt = Taxed() });
        client.Pump();

        client.Answer(new AttackersDeclaredAnswer { Attacks = [At(1, 2), At(2, 2)] });
        for (int i = 0; i < 10 && client.IsSettling; i++)
        {
            client.Pump();
        }

        var declared = (AttackersDeclaredAnswer)transport.Sent.OfType<AnswerMessage>().Single().Answer;
        Assert.Equal([(1, 2), (2, 2)], declared.Attacks.Select(attack => (attack.Attacker.Value, attack.TargetPlayer)));
    }
}
