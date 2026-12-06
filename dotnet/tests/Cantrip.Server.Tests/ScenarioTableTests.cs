using Cantrip.Client;
using Cantrip.Protocol;
using Cantrip.Server.Host;
using Cantrip.Server.Rules;
using Cantrip.TestKit;
using Xunit;
using Xunit.Abstractions;

namespace Cantrip.Server.Tests;

/// <summary>
/// Scenarios played at a real table (docs/scenarios-in-the-browser.md): a real server dealing through the real native
/// host, the script answering Bot2, and Bot1 a protocol client over a real socket sending exactly what each step says the
/// script means. What a browser seat does with clicks, done here with the answers themselves: it proves the table's half,
/// so a browser run that fails is the page's. On the wall clock because it is a socket and a process; it skips, saying
/// so, when the host binary has not been built.
/// </summary>
[Trait("Category", "WallClock")]
public sealed class ScenarioTableTests(ITestOutputHelper output)
{
    private static readonly TimeSpan Patience = TimeSpan.FromSeconds(30);

    [Theory]
    [InlineData("duress-takes-the-named-card")]
    [InlineData("black-lotus-sacrificed-for-mana-is-taken-back-and-can-be-used-again")]
    [InlineData("lotus-petal-and-a-forest-are-taken-back-latest-first")]
    [InlineData("a-land-tapped-while-paying-is-taken-back-and-the-cast-once-paid-is-not")]
    [InlineData("pentad-prism-spending-a-charge-counter-is-taken-back")]
    [InlineData("a-treasure-sacrificed-for-mana-is-taken-back")]
    [InlineData("lions-eye-diamond-and-chromatic-star-are-not-taken-back")]
    public async Task A_scenario_passes_with_bot1_a_client_at_a_real_table(string name)
    {
        if (!File.Exists(NativeHostProcess.Locate()))
        {
            output.WriteLine($"Skipped: no cantrip-native-host at {NativeHostProcess.Locate()}.");
            return;
        }

        ScenarioVerdict verdict = await PlayAsync(name, (client, expected) => client.Answer(expected.Answer!));
        Assert.True(verdict.Passed, verdict.Report);
    }

    /// <summary>The table's half of strictness: a seat answering other than the script means fails the scenario at the line.</summary>
    [Fact]
    public async Task A_client_answering_otherwise_fails_the_scenario_at_the_line()
    {
        if (!File.Exists(NativeHostProcess.Locate()))
        {
            output.WriteLine($"Skipped: no cantrip-native-host at {NativeHostProcess.Locate()}.");
            return;
        }

        ScenarioVerdict verdict = await PlayAsync(
            "duress-takes-the-named-card",
            (client, expected) => client.Answer(expected.Line is null ? expected.Answer! : new PassAnswer()));
        Assert.False(verdict.Passed);
        Assert.Contains("Bot1 answered", verdict.Report, StringComparison.Ordinal);
    }

    /// <summary>
    /// A seat that keeps its attacks within its mana (<see cref="AttackCosts.Within(GameClient, DeclareAttackersPromptMessage,
    /// List{AttackMessage})"/>: RandomPlay, AutoPlay, the language-model client) proposing the declaration the script says,
    /// which it can pay: kept as it is, judged payable by the host with its attackers tapped (CR 508.1f), declared and paid,
    /// never taken back. Rosheen Meanderer's mana alone paying Memnite's {X} under Sphere of Safety (CR 106.6); Esika, God of
    /// the Tree, with vigilance (CR 702.20b), paying Propaganda's {2} for itself; The Mightstone and Weakstone's mana paying
    /// Propaganda's.
    /// </summary>
    [Theory]
    [InlineData("attack-cost-advice-counts-rosheen-meanderers-mana-for-sphere-of-safetys-x-total-alone")]
    [InlineData("attack-cost-advice-keeps-a-vigilant-creatures-mana-and-takes-an-attacking-llanowar-elves")]
    [InlineData("attack-cost-advice-counts-the-mightstones-mana-not-mishras-workshops-and-is-absent-untaxed")]
    public async Task A_seat_within_its_mana_declares_the_scripted_attack_it_can_pay_and_pays_it(string name)
    {
        if (!File.Exists(NativeHostProcess.Locate()))
        {
            output.WriteLine($"Skipped: no cantrip-native-host at {NativeHostProcess.Locate()}.");
            return;
        }

        int declared = 0;
        ScenarioVerdict verdict = await PlayAsync(name, (client, expected) =>
        {
            if (client.Prompt!.Prompt is DeclareAttackersPromptMessage prompt && expected.Answer is AttackersDeclaredAnswer scripted)
            {
                Assert.False(prompt.TakenBack, "a declaration was taken back");
                List<AttackMessage> kept = AttackCosts.Within(client, prompt, [.. scripted.Attacks]);
                Assert.Equal(scripted.Attacks.Select(attack => attack.Attacker), kept.Select(attack => attack.Attacker));
                declared++;
                client.Answer(new AttackersDeclaredAnswer { Attacks = kept });
                return;
            }

            client.Answer(expected.Answer!);
        });
        Assert.True(verdict.Passed, verdict.Report);
        Assert.True(declared > 0, "Bot1 was never asked to declare attackers");
    }

    /// <summary>
    /// AutoPlay's own declaration of attackers - every creature that may attack - kept within the mana there is: the host
    /// judges each declaration proposed with its attackers tapped (CR 508.1f), and AutoPlay sends only one judged payable,
    /// the one the script says, which is paid; none is taken back. Rosheen Meanderer and Memnite under Sphere of Safety with
    /// an Island (Rosheen attacking taps her four away: Memnite alone); Supportive Parents and two Memnites with an Island
    /// ("tap two untapped creatures": both Memnites attacking leave Parents nothing to tap, so one Memnite); Gaea's Cradle and
    /// two Memnites under Propaganda (Cradle's yield, not stated, worked out: 2, so one Memnite's {2}).
    /// </summary>
    [Theory]
    [InlineData("attack-cost-advice-takes-away-rosheen-meanderers-mana-when-she-attacks-and-memnite-attacks-alone")]
    [InlineData("attack-cost-advice-is-judged-for-each-declaration-with-supportive-parents-tapping-two-creatures")]
    [InlineData("attack-cost-advice-works-out-gaeas-cradles-mana-for-each-declaration")]
    public async Task AutoPlay_declares_only_an_attack_the_host_judged_payable(string name)
    {
        if (!File.Exists(NativeHostProcess.Locate()))
        {
            output.WriteLine($"Skipped: no cantrip-native-host at {NativeHostProcess.Locate()}.");
            return;
        }

        int declared = 0;
        ScenarioVerdict verdict = await PlayAsync(name, (client, expected) =>
        {
            if (client.Prompt!.Prompt is DeclareAttackersPromptMessage prompt)
            {
                Assert.False(prompt.TakenBack, "a declaration was taken back");
                declared++;
                Assert.True(AutoPlay.Act(client));
                return;
            }

            client.Answer(expected.Answer!);
        });
        Assert.True(verdict.Passed, verdict.Report);
        Assert.Equal(1, declared);
    }

    /// <summary>
    /// AutoPlay's declaration and its answer to the optional cost to attack asked after it (CR 508.1g: enlist, CR 702.154a):
    /// Coalition Skyknight attacks alone under Propaganda, judged payable with Llanowar Elves' mana and Mox Emerald's, and
    /// AutoPlay enlists nothing - the Elves it was offered are what pays (#3847) - so the {2} is paid and the declaration is
    /// never taken back.
    /// </summary>
    [Fact]
    public async Task AutoPlay_enlists_nothing_its_declarations_payment_needs()
    {
        if (!File.Exists(NativeHostProcess.Locate()))
        {
            output.WriteLine($"Skipped: no cantrip-native-host at {NativeHostProcess.Locate()}.");
            return;
        }

        int declared = 0;
        int enlisted = 0;
        ScenarioVerdict verdict = await PlayAsync("attack-cost-advice-coalition-skyknight-under-propaganda-enlists-nothing-its-payment-needs", (client, expected) =>
        {
            switch (client.Prompt!.Prompt)
            {
                case DeclareAttackersPromptMessage prompt:
                    Assert.False(prompt.TakenBack, "a declaration was taken back");
                    declared++;
                    Assert.True(AutoPlay.Act(client));
                    return;
                case ChooseCardsPromptMessage { Purpose: CardChoicePurposeView.Enlist }:
                    enlisted++;
                    Assert.True(AutoPlay.Act(client));
                    return;
                default:
                    client.Answer(expected.Answer!);
                    return;
            }
        });
        Assert.True(verdict.Passed, verdict.Report);
        Assert.Equal((1, 1), (declared, enlisted));
    }

    private static async Task<ScenarioVerdict> PlayAsync(string name, Action<GameClient, ScenarioExpected> answer)
    {
        ScenarioSpec scenario = ScenarioSpec.Load(Path.Combine(RepoRoot.Path, "scenarios", name + ".cantrip"), [1]);
        await using ScenarioTable table = await ScenarioTable.StartAsync(scenario, RepoRoot.ContentRoot);
        var client = new GameClient(await WebSocketTransport.ConnectAsync(table.Address));
        client.Join("You", 1);
        try
        {
            while (true)
            {
                ScenarioProgress progress = await table.NextAsync(Patience);
                if (progress.Verdict is { } verdict)
                {
                    return verdict;
                }

                if (progress.Expected is not { Seat: 1 } expected)
                {
                    continue;
                }

                await PromptedAsync(client, expected.RequestId);
                if (expected.Undo)
                {
                    client.Answer(TakeUndo(client.Prompt!.Prompt));
                }
                else
                {
                    answer(client, expected);
                }

                // An answer settled with the host (a declaration checked before it is sent) goes once its verdicts are in.
                await SettledAsync(client);
            }
        }
        finally
        {
            client.Disconnect();
        }
    }

    /// <summary>Pumps the client until the answer it is settling with the host is sent.</summary>
    private static async Task SettledAsync(GameClient client)
    {
        DateTime deadline = DateTime.UtcNow + Patience;
        while (client.IsSettling)
        {
            if (DateTime.UtcNow > deadline)
            {
                throw new TimeoutException("The client never finished settling its answer with the host.");
            }

            if (client.Pump() == 0)
            {
                await Task.Delay(5);
            }
        }
    }

    /// <summary>Pumps the client until it holds the question the table is asking.</summary>
    private static async Task PromptedAsync(GameClient client, int requestId)
    {
        DateTime deadline = DateTime.UtcNow + Patience;
        while (client.Prompt?.RequestId != requestId)
        {
            if (DateTime.UtcNow > deadline)
            {
                throw new TimeoutException($"The client never got request {requestId}; it holds {client.Prompt?.Describe() ?? "nothing"}.");
            }

            if (client.Pump() == 0)
            {
                await Task.Delay(5);
            }
        }
    }

    private static TakeActionAnswer TakeUndo(PromptPayload prompt)
    {
        List<ActionOptionMessage> options = prompt switch
        {
            PriorityPromptMessage priority => priority.Options,
            PayCostsPromptMessage pay => pay.Options,
            _ => [],
        };
        ActionOptionMessage undo = options.Single(option => option.Kind == ActionKindView.UndoManaAbility);
        return new TakeActionAnswer { Kind = undo.Kind, Source = undo.Source };
    }
}
