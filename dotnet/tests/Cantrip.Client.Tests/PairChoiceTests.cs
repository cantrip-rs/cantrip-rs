using Cantrip.Protocol;
using Xunit;
using static Cantrip.Client.Tests.TacticsBoard;

namespace Cantrip.Client.Tests;

/// <summary>
/// Soulbond (CR 702.95a): as a soulbond ability resolves, its controller may pair the creature with soulbond with up to one
/// unpaired creature they control - the one that entered, when another creature entering triggered it. The caption names
/// what is paired, declining is an answer, and the paired creatures say so in the language model's text of them.
/// </summary>
public sealed class PairChoiceTests
{
    private static ObjectView Creature(int handle, string name) => new()
    {
        Handle = Handle(handle),
        Zone = ZoneKindView.Battlefield,
        ZoneOwner = Me,
        Kind = ObjectKindView.Card,
        Owner = Me,
        Controller = Me,
        Name = name,
        ManaValue = 2,
        CardTypes = [CardTypeView.Creature],
        Power = 2,
        Toughness = 2,
    };

    private static ChooseCardsPromptMessage Choice(params int[] creatures) => new()
    {
        Player = Me,
        Owner = Me,
        Source = Handle(90),
        Purpose = CardChoicePurposeView.Pair,
        Cards = [.. creatures.Select(Handle)],
        Verdict = new() { Addable = [.. creatures.Select(Handle)], Complete = true, CompleteAlone = [.. creatures.Select(Handle)] },
        Count = 1,
        CountKind = CountKindView.UpTo,
        Kind = "creature",
    };

    private static GameClient Board() => Seated([Creature(90, "Trusted Forcemage"), Creature(10, "Grizzly Bears"), Creature(11, "Hill Giant")]);

    [Fact]
    public void The_caption_offers_a_pairing_and_declining_is_an_answer()
    {
        GameClient client = Board();
        ChooseCardsPromptMessage prompt = Choice(10, 11);

        CardChoicePresentation none = CardChoicePresentation.Describe(client, prompt, []);
        Assert.Equal("Trusted Forcemage has soulbond: you may pair it with another unpaired creature you control", none.Title);
        Assert.Equal("Don't pair", none.Confirm);
        Assert.True(none.CanSubmit);
        Assert.Contains("stays unpaired", none.Detail);

        CardChoicePresentation giant = Judged(client, prompt, [11]);
        Assert.Equal("Pair them", giant.Confirm);
        Assert.Contains("Trusted Forcemage and Hill Giant stay paired for as long as you control both of them", giant.Detail);
        Assert.True(giant.CanSubmit);
    }

    [Fact]
    public void Another_creature_entering_is_named_as_the_one_it_may_pair_with()
    {
        GameClient client = Board();
        CardChoicePresentation shown = CardChoicePresentation.Describe(client, Choice(10), []);
        Assert.Equal("Trusted Forcemage has soulbond: you may pair it with Grizzly Bears", shown.Title);
        Assert.Equal(ZoneKindView.Battlefield, shown.BoardZone);
    }
}
