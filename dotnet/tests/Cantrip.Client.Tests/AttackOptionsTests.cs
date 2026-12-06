using Cantrip.Protocol;
using Xunit;

namespace Cantrip.Client.Tests;

/// <summary>
/// An optional cost to attack asked after the declaration (CR 508.1g: enlist's tap, CR 702.154a) of a seat that keeps its
/// attacks within its mana (<see cref="AttackCosts.Within(GameClient, DeclareAttackersPromptMessage, List{AttackMessage})"/>):
/// declined while its declaration costs something, since the host judged that declaration payable without it and the
/// creature tapped may be the one whose mana pays it (#3847); paid as before where the declaration costs nothing.
/// </summary>
public sealed class AttackOptionsTests
{
    private static readonly ViewHandle Skyknight = new(1);
    private static readonly ViewHandle Elves = new(2);

    /// <summary>A host that judges every declaration legal and payable.</summary>
    private sealed class Judging : IGameTransport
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
                    Verdict = new AttackVerdictView { Complete = true, Cost = check.Attacks.Count == 0 ? string.Empty : "{2}", Payable = true, CanPayCosts = 2, CanPayXCosts = 2 },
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

    /// <summary>
    /// Coalition Skyknight may attack seat 2, at {2} under Propaganda where <paramref name="taxed"/>; Llanowar Elves stays home,
    /// its mana and a Mox's the 2 there is.
    /// </summary>
    private static DeclareAttackersPromptMessage Declaration(bool taxed) => new()
    {
        Player = 1,
        Eligible = [Skyknight],
        AttackablePlayers = [2],
        Costs = taxed ? [new AttackCostMessage { Attacker = Skyknight, TargetPlayer = 2, Cost = "{2}", ManaValue = 2, Generic = 2 }] : [],
        CanPay = 2,
        CanPayCosts = 2,
        CanPayXCosts = 2,
        Verdict = new AttackVerdictView { Complete = true, Payable = true, Addable = [new AttackMessage { Attacker = Skyknight, TargetPlayer = 2 }] },
    };

    /// <summary>The Skyknight's enlist, offering the Elves.</summary>
    private static ChooseCardsPromptMessage Enlist() => new()
    {
        Player = 1,
        Owner = 1,
        Source = Skyknight,
        Purpose = CardChoicePurposeView.Enlist,
        Cards = [Elves],
        Verdict = new() { Addable = [Elves], Complete = true, CompleteAlone = [Elves] },
        Count = 1,
        CountKind = CountKindView.UpTo,
        Kind = "creature",
    };

    /// <summary>The seat declares, through <paramref name="act"/>, then is asked to enlist: what it enlists.</summary>
    private static List<ViewHandle> Enlisted(bool taxed, Func<GameClient, bool> act)
    {
        var transport = new Judging();
        var client = new GameClient(transport);
        transport.Inbound.Enqueue(new PromptMessage { RequestId = 5, Prompt = Declaration(taxed) });
        client.Pump();
        Assert.True(act(client));
        for (int i = 0; i < 10 && client.IsSettling; i++)
        {
            client.Pump();
        }

        var declared = (AttackersDeclaredAnswer)transport.Sent.OfType<AnswerMessage>().Single().Answer;
        Assert.Equal([Skyknight], declared.Attacks.Select(attack => attack.Attacker));

        transport.Inbound.Enqueue(new PromptMessage { RequestId = 6, Prompt = Enlist() });
        client.Pump();
        Assert.True(act(client));
        AnswerMessage enlisted = transport.Sent.OfType<AnswerMessage>().Last();
        Assert.Equal(6, enlisted.RequestId);
        return ((CardsChosenAnswer)enlisted.Answer).Cards;
    }

    [Fact]
    public void AutoPlay_enlists_nothing_after_a_declaration_that_costs_mana()
    {
        Assert.Empty(Enlisted(taxed: true, AutoPlay.Act));
    }

    [Fact]
    public void AutoPlay_enlists_as_before_after_a_declaration_that_costs_nothing()
    {
        Assert.Equal([Elves], Enlisted(taxed: false, AutoPlay.Act));
    }

    [Fact]
    public void RandomPlay_enlists_nothing_after_a_declaration_that_costs_mana()
    {
        // Every seed: whatever it draws, the enlist is declined - and the Skyknight is still declared.
        for (int seed = 0; seed < 20; seed++)
        {
            var random = new RandomPlay(seed);
            var transport = new Judging();
            var client = new GameClient(transport);
            transport.Inbound.Enqueue(new PromptMessage { RequestId = 5, Prompt = Declaration(taxed: true) });
            client.Pump();
            AttackCosts.Within(client, Declaration(taxed: true), [new AttackMessage { Attacker = Skyknight, TargetPlayer = 2 }]);

            transport.Inbound.Enqueue(new PromptMessage { RequestId = 6, Prompt = Enlist() });
            client.Pump();
            Assert.True(random.Act(client));
            var enlisted = (CardsChosenAnswer)transport.Sent.OfType<AnswerMessage>().Last().Answer;
            Assert.Empty(enlisted.Cards);
        }
    }

    [Fact]
    public void An_enlist_answered_by_default_taps_nothing()
    {
        Assert.Empty(((CardsChosenAnswer)Enlist().Default()).Cards);
    }

    [Fact]
    public void Only_enlist_is_declined()
    {
        var transport = new Judging();
        var client = new GameClient(transport);
        AttackCosts.Within(client, Declaration(taxed: true), [new AttackMessage { Attacker = Skyknight, TargetPlayer = 2 }]);
        ChooseCardsPromptMessage other = Enlist();
        other.Purpose = CardChoicePurposeView.Band;
        Assert.False(AttackCosts.DeclinesOptional(client, other));
        Assert.True(AttackCosts.DeclinesOptional(client, Enlist()));
    }
}
