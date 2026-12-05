using System.Text.Json.Nodes;
using Cantrip.Client;
using Cantrip.Protocol;
using Cantrip.Server.Rules;
using Xunit;

namespace Cantrip.Advisor.Tests;

/// <summary>
/// The neural bot's seat at the advisor's table, against a fake AI host and a clock that moves only when the seat waits on
/// it: a search that makes no answer, or an answer the table keeps refusing, costs the bot a decision - the prompt's own
/// default - and never leaves the person's table waiting on the seat until its clock runs out.
/// </summary>
public sealed class NeuralOpponentTests
{
    private const int Bot = 2;

    /// <summary>What every question here asks: a number from 1 to 5, whose default is 1 and the network's answer 4.</summary>
    private static ChooseNumberPromptMessage Number() => new() { Player = Bot, Least = 1, Most = 5 };

    [Fact]
    public void A_search_that_makes_no_answer_sends_the_prompts_default_at_once()
    {
        var clock = new Clock();
        var search = new Search(clock) { Answer = id => NoAnswer(id) };
        (Held table, GameClient client) = Seat();
        var logs = new List<string>();
        var bot = new NeuralOpponent(search, clock, logs.Add);

        Ask(table, client, 7);
        Assert.True(bot.Act(client));

        Assert.Equal(1u, Answered(table, 0).Value);
        Assert.Equal(1, bot.Fallbacks);
        Assert.Equal(TimeSpan.Zero, clock.Waited);
        Assert.Contains(logs, line => line.Contains("panicked", StringComparison.Ordinal));
    }

    [Fact]
    public void A_search_that_never_answers_sends_the_default_once_its_patience_is_spent_and_asks_the_next_question_afresh()
    {
        var clock = new Clock();
        var search = new Search(clock);
        (Held table, GameClient client) = Seat();
        var bot = new NeuralOpponent(search, clock, _ => { });

        Ask(table, client, 7);
        Assert.True(bot.Act(client));

        Assert.Equal(1u, Answered(table, 0).Value);
        Assert.InRange(clock.Waited, NeuralOpponent.Patience, NeuralOpponent.Patience + TimeSpan.FromSeconds(1));
        Assert.False(bot.Retrying);

        // The AI host answers again: the next question is the network's, the late result of the last one passed over.
        search.Answer = id => Answered(id, 4);
        search.Results.Enqueue(NoAnswer(7));
        Ask(table, client, 8);
        Assert.True(bot.Act(client));

        Assert.Equal(4u, Answered(table, 1).Value);
        Assert.True(bot.Retrying);
        Assert.Equal(1, bot.Fallbacks);
    }

    [Fact]
    public void An_answer_the_table_keeps_refusing_ends_in_the_default_and_a_refused_default_in_a_concession()
    {
        var clock = new Clock();
        var search = new Search(clock) { Answer = id => Answered(id, 4) };
        (Held table, GameClient client) = Seat();
        var bot = new NeuralOpponent(search, clock, _ => { });

        // A refusal is the identical question asked again. The network is asked twice, then the default is sent.
        for (int i = 0; i < NeuralOpponent.Attempts + 1; i++)
        {
            Ask(table, client, 7);
            Assert.True(bot.Act(client));
        }

        Assert.Equal([4u, 4u, 1u], table.Sent.OfType<AnswerMessage>().Select(sent => ((NumberChosenAnswer)sent.Answer).Value));
        Assert.Equal(NeuralOpponent.Attempts, search.Started.Count);
        Assert.False(bot.Retrying);

        // The default refused too: the seat has no answer the table takes, and gives the game up.
        Ask(table, client, 7);
        Assert.True(bot.Act(client));
        Assert.IsType<ConcedeMessage>(table.Sent[^1]);
        Assert.True(bot.Conceded);

        Assert.False(bot.Act(client));
        Assert.Single(table.Sent.OfType<ConcedeMessage>());
        Assert.Equal(NeuralOpponent.Attempts, search.Started.Count);
    }

    [Fact]
    public void A_question_the_AI_host_has_not_taken_is_asked_again_until_its_patience_is_spent()
    {
        var clock = new Clock();
        var search = new Search(clock) { Takes = false, Answer = id => Answered(id, 4) };
        (Held table, GameClient client) = Seat();
        var bot = new NeuralOpponent(search, clock, _ => { });

        // Not taken yet: nothing is sent, and the search is asked for again once its pace allows, not at every step.
        Ask(table, client, 7);
        Assert.False(bot.Act(client));
        Assert.Empty(table.Sent.OfType<AnswerMessage>());
        Assert.False(bot.Act(client));
        Assert.Equal(1, search.Asks);

        search.Takes = true;
        clock.Advance(TimeSpan.FromMilliseconds(30));
        Assert.True(bot.Act(client));
        Assert.Equal(2, search.Asks);
        Assert.Equal(4u, Answered(table, 0).Value);

        // Never taken: once the question's patience is spent, the default.
        search.Takes = false;
        Ask(table, client, 8);
        Assert.False(bot.Act(client));
        clock.Advance(NeuralOpponent.Patience);
        Assert.True(bot.Act(client));
        Assert.Equal(1u, Answered(table, 1).Value);
        Assert.Equal(1, bot.Fallbacks);
    }

    /// <summary>
    /// How sending to an AI host that has gone fails: exited before the send (<see cref="AdvisorAiHost.Send"/>'s check),
    /// exited between that check and the write (the pipe ended), or disposed with the table.
    /// </summary>
    public static TheoryData<string> Departures => ["exited", "pipe", "disposed"];

    [Theory]
    [MemberData(nameof(Departures))]
    public void An_AI_host_that_has_gone_costs_the_decision_not_the_seat(string departure)
    {
        var clock = new Clock();
        var search = new Search(clock)
        {
            Gone = departure switch
            {
                "exited" => new InvalidOperationException("cantrip-advisor-host has exited with code 101."),
                "pipe" => new IOException("The pipe has been ended."),
                _ => new ObjectDisposedException(nameof(AdvisorAiHost)),
            },
        };
        (Held table, GameClient client) = Seat();
        var bot = new NeuralOpponent(search, clock, _ => { });

        Ask(table, client, 7);
        Assert.True(bot.Act(client));

        Assert.Equal(1u, Answered(table, 0).Value);
        Assert.Equal(1, bot.Fallbacks);
    }

    private static (Held Table, GameClient Client) Seat()
    {
        var table = new Held();
        var client = new GameClient(table);
        table.Inbound.Enqueue(new WelcomeMessage { Seat = Bot, PlayerNames = ["You", "Neural"] });
        client.Pump();
        return (table, client);
    }

    private static void Ask(Held table, GameClient client, int requestId)
    {
        table.Inbound.Enqueue(new PromptMessage { RequestId = requestId, Prompt = Number() });
        client.Pump();
    }

    private static NumberChosenAnswer Answered(Held table, int index) =>
        (NumberChosenAnswer)table.Sent.OfType<AnswerMessage>().ElementAt(index).Answer;

    private static JsonNode Answered(int requestId, uint value) => new JsonObject
    {
        ["GameId"] = 1,
        ["Seat"] = Bot,
        ["RequestId"] = requestId,
        ["Answer"] = JsonNode.Parse(ProtocolJson.Serialize<AnswerPayload>(new NumberChosenAnswer { Value = value })),
    };

    /// <summary>A result with no answer, as the AI host writes one when it caught a panic in the search.</summary>
    private static JsonNode NoAnswer(int requestId) => new JsonObject
    {
        ["GameId"] = 1,
        ["Seat"] = Bot,
        ["RequestId"] = requestId,
        ["Error"] = "the network's answer panicked",
    };

    /// <summary>A clock that moves only when it is moved: by the seat waiting on a result, or by the test.</summary>
    private sealed class Clock : TimeProvider
    {
        private static readonly DateTimeOffset Start = new(2026, 1, 1, 0, 0, 0, TimeSpan.Zero);

        private DateTimeOffset _now = Start;

        public TimeSpan Waited => _now - Start;

        public override DateTimeOffset GetUtcNow() => _now;

        public void Advance(TimeSpan by) => _now += by;
    }

    /// <summary>The AI host as the seat sees it: each search started makes <see cref="Answer"/>'s result, or none.</summary>
    private sealed class Search(Clock clock) : IOpponentSearch
    {
        /// <summary>The result a search for a request makes; null, or none set, it makes none at all.</summary>
        public Func<int, JsonNode?>? Answer { get; set; }

        /// <summary>Whether the mirror takes a request; false, it has not reached it.</summary>
        public bool Takes { get; set; } = true;

        /// <summary>What sending to the AI host throws, once it has gone; null while it is there.</summary>
        public Exception? Gone { get; init; }

        public Queue<JsonNode> Results { get; } = [];

        /// <summary>The requests whose searches were started.</summary>
        public List<int> Started { get; } = [];

        /// <summary>How many times a search was asked for, taken or not.</summary>
        public int Asks { get; private set; }

        public bool Start(int requestId)
        {
            Asks++;
            if (Gone is { } gone)
            {
                throw gone;
            }

            if (!Takes)
            {
                return false;
            }

            Started.Add(requestId);
            if (Answer?.Invoke(requestId) is { } result)
            {
                Results.Enqueue(result);
            }

            return true;
        }

        public JsonNode? Result(TimeSpan wait)
        {
            if (Results.TryDequeue(out JsonNode? result))
            {
                return result;
            }

            clock.Advance(wait);
            return null;
        }
    }

    /// <summary>The table's side of the seat's connection: what it is sent is kept, what it says is queued.</summary>
    private sealed class Held : IGameTransport
    {
        public Queue<ServerMessage> Inbound { get; } = [];

        public List<ClientMessage> Sent { get; } = [];

        public bool IsConnected => true;

        public void Send(ClientMessage message) => Sent.Add(message);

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
}
