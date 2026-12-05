using System.Text.Json;
using System.Text.Json.Nodes;
using Cantrip.Client;
using Cantrip.Protocol;
using Cantrip.Server.Rules;

namespace Cantrip.Advisor;

/// <summary>What the neural bot's seat asks of the advisor's AI host (<see cref="AdvisorTable"/>).</summary>
internal interface IOpponentSearch
{
    /// <summary>
    /// Starts the AI host's search for the bot's request <paramref name="requestId"/> (<c>AiStart</c>): whether its mirror
    /// took that request. False while the mirror has not reached it, or once it has gone.
    /// </summary>
    bool Start(int requestId);

    /// <summary>The AI host's next result for the bot's seat (an <c>AiResult</c>), or null if none comes within <paramref name="wait"/>.</summary>
    JsonNode? Result(TimeSpan wait);
}

/// <summary>
/// The neural bot's seat: each question asked of the advisor's AI host, its answer sent as the seat's own.
/// <para>
/// A search that makes no answer - the AI host caught a panic in it or had none to give, or nothing came in
/// <see cref="Patience"/> - costs the bot a decision, not the person their game: the seat sends the prompt's own default,
/// which is always legal, as the other automatic seats do (<see cref="RandomPlay"/>, the language model's seat). So does a
/// question whose answer the table has refused <see cref="Attempts"/> times, since a search seeded by the request makes
/// the same answer again. Should the table refuse even the default, the seat has no answer it takes and concedes, rather
/// than leave the person waiting on it until its clock runs out.
/// </para>
/// </summary>
internal sealed class NeuralOpponent(IOpponentSearch search, TimeProvider time, Action<string> log) : IAutoPlayer
{
    /// <summary>How long one question is waited on before the seat gives up on the network's answer to it.</summary>
    public static readonly TimeSpan Patience = TimeSpan.FromSeconds(180);

    /// <summary>How many of the network's answers to one question the table may refuse before the default is sent.</summary>
    public const int Attempts = 2;

    /// <summary>How long one wait for a result lasts before the seat looks at its clock again.</summary>
    private static readonly TimeSpan Slice = TimeSpan.FromSeconds(1);

    /// <summary>
    /// How soon a search the AI host did not take is asked for again. Each <c>AiStart</c> its mirror answers with
    /// <c>Started</c> queues a search, so a mirror at another request is not sent one at every step of the seat's loop.
    /// </summary>
    private static readonly TimeSpan Pace = TimeSpan.FromMilliseconds(30);

    /// <summary>When the next <c>AiStart</c> may be sent, after one the AI host did not take.</summary>
    private DateTimeOffset _nextStart;

    /// <summary>The question being decided.</summary>
    private int _askedId = -1;

    /// <summary>The question last answered, so the same one asked again is recognised as a refusal.</summary>
    private int _answeredId = -1;

    /// <summary>When the wait on the network's answer to <see cref="_askedId"/> ends.</summary>
    private DateTimeOffset _until;

    /// <summary>How many of the network's answers to <see cref="_askedId"/> the table has refused.</summary>
    private int _refused;

    /// <summary>Whether the prompt's default was sent for <see cref="_askedId"/>.</summary>
    private bool _defaulted;

    /// <summary>How many questions were answered with the prompt's default, the network having made no answer the table took.</summary>
    public int Fallbacks { get; private set; }

    /// <summary>Whether the seat gave the game up, the table having refused even the prompt's default.</summary>
    public bool Conceded { get; private set; }

    /// <summary>Until the default is sent: after it, a refusal ends in a concession.</summary>
    public bool Retrying => !_defaulted;

    public bool Act(GameClient client)
    {
        ArgumentNullException.ThrowIfNull(client);
        if (client.IsOver || Conceded || client.Prompt is not { } asked)
        {
            return false;
        }

        if (asked.RequestId != _askedId)
        {
            _askedId = asked.RequestId;
            _refused = 0;
            _defaulted = false;
            _nextStart = DateTimeOffset.MinValue;
            _until = time.GetUtcNow() + Patience;
        }
        else if (asked.RequestId == _answeredId)
        {
            // The identical question asked again after an answer: the table refused it.
            _answeredId = -1;
            if (_defaulted)
            {
                log($"The table refused the bot's default answer to request {asked.RequestId} ({asked.Prompt.GetType().Name}): the bot concedes.");
                Conceded = true;
                client.Concede();
                return true;
            }

            _refused++;
            _until = time.GetUtcNow() + Patience;
        }

        AnswerPayload? answer = null;
        string? failure;
        if (_refused >= Attempts)
        {
            failure = $"the table refused its answer {_refused} times";
        }
        else
        {
            answer = Network(asked.RequestId, out failure);
            if (answer is null && failure is null)
            {
                // The AI host has not taken the question yet: it is asked again on the seat's next step.
                return false;
            }
        }

        if (answer is null)
        {
            log($"The neural bot made no answer to request {asked.RequestId} ({failure}): it sends the prompt's own.");
            Fallbacks++;
            _defaulted = true;
            answer = asked.Prompt.Default();
        }

        _answeredId = asked.RequestId;
        client.Answer(answer);
        return true;
    }

    /// <summary>
    /// The network's answer to the request, or null: with <paramref name="failure"/> null, the AI host has not taken the
    /// request yet and has time left to; otherwise it made no answer, and <paramref name="failure"/> says why.
    /// </summary>
    private AnswerPayload? Network(int requestId, out string? failure)
    {
        failure = null;
        DateTimeOffset now = time.GetUtcNow();
        if (now < _nextStart)
        {
            return null;
        }

        try
        {
            if (!search.Start(requestId))
            {
                if (now >= _until)
                {
                    failure = $"the AI host did not take it in {Patience.TotalSeconds:N0}s";
                }

                _nextStart = now + Pace;
                return null;
            }

            while (time.GetUtcNow() < _until)
            {
                // A result for an earlier request, one given up on before its answer came, is passed over.
                if (search.Result(Slice) is not { } result || result["RequestId"]?.GetValue<int>() != requestId)
                {
                    continue;
                }

                if (result["Answer"] is JsonNode answer && ProtocolJson.Deserialize<AnswerPayload>(answer.ToJsonString()) is { } payload)
                {
                    return payload;
                }

                failure = result["Error"]?.ToString() is { Length: > 0 } error ? error : "its result held no answer";
                return null;
            }

            failure = $"none came in {Patience.TotalSeconds:N0}s";
            return null;
        }
        catch (Exception error) when (error is TimeoutException or InvalidOperationException or IOException or JsonException)
        {
            // The AI host did not reply, has gone (an ObjectDisposedException is an InvalidOperationException; a pipe the
            // host closed between the check that it is running and the write, an IOException), or wrote an answer that is none.
            failure = error.Message;
            return null;
        }
    }
}
