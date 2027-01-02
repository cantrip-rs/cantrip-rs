using Cantrip.Protocol;
using Xunit;
using static Cantrip.Client.Llm.Tests.Board;

namespace Cantrip.Client.Llm.Tests;

/// <summary>
/// What a model is told: the zone a card is cast from and the way it is cast, where the cards of a choice are and what is done
/// with them, whose library is searched and where the cards go. Each said as the engine says it, not as a purpose it was once
/// read as.
/// </summary>
public sealed class WordingTests
{
    [Fact]
    public void Tapping_a_land_to_pay_does_not_tell_the_model_to_tap_creatures()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView land = In(Card(3, "Forest", "{0}"), ZoneKindView.Battlefield, Me);
        ObjectView other = In(Card(4, "Island", "{0}"), ZoneKindView.Battlefield, Me);
        new Decisions(chooser).Answer(Seated(land, other), new ChooseCardsPromptMessage
        {
            Player = Me, Source = Handle(9), Purpose = CardChoicePurposeView.TapToPay,
            Cards = [land.Handle, other.Handle], Verdict = new() { Addable = [land.Handle, other.Handle] }, Count = 1,
        });

        Assert.Contains("tap eligible permanents", chooser.Asked[0].Heading, StringComparison.Ordinal);
        Assert.DoesNotContain("tap creatures", chooser.Asked[0].Heading, StringComparison.Ordinal);
    }

    [Fact]
    public void Bands_with_other_preserves_choices_without_ordinary_banding()
    {
        var chooser = new ScriptedChooser([0, 1]);
        ObjectView first = In(Card(3, "Reptil", "{2}{G}"), ZoneKindView.Battlefield, Me);
        ObjectView second = In(Card(4, "Rick Jones", "{W}"), ZoneKindView.Battlefield, Me);
        var answer = Assert.IsType<CardsChosenAnswer>(new Decisions(chooser).Answer(Seated(first, second), new ChooseCardsPromptMessage
        {
            Player = Me, Source = Handle(9), Purpose = CardChoicePurposeView.Band,
            Cards = [first.Handle, second.Handle], WithoutBanding = [first.Handle, second.Handle],
            Verdict = new() { Addable = [first.Handle, second.Handle], Complete = true },
            Count = 2, CountKind = CountKindView.UpTo,
        }));

        Assert.Equal(new[] { first.Handle, second.Handle }, answer.Cards);
        Assert.Contains("bands with other", chooser.Asked[0].Heading, StringComparison.Ordinal);
        Assert.DoesNotContain("has banding", chooser.Asked[0].Heading, StringComparison.Ordinal);
    }

    [Fact]
    public void Restricted_untapping_does_not_ask_the_model_for_an_exact_candidate_count()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView artifact = In(Card(3, "Sol Ring", "{1}"), ZoneKindView.Battlefield, Me);
        ObjectView second = In(Card(4, "Mox Jet", "{0}"), ZoneKindView.Battlefield, Me);
        ObjectView third = In(Card(5, "Mox Pearl", "{0}"), ZoneKindView.Battlefield, Me);
        ObjectView fourth = In(Card(6, "Mox Ruby", "{0}"), ZoneKindView.Battlefield, Me);
        new Decisions(chooser).Answer(Seated(artifact, second, third, fourth), new ChooseCardsPromptMessage
        {
            Player = Me, Source = Handle(9), Purpose = CardChoicePurposeView.Untap,
            Cards = [artifact.Handle, second.Handle, third.Handle, fourth.Handle],
            Verdict = new() { Addable = [artifact.Handle, second.Handle, third.Handle, fourth.Handle] },
            Count = 3, CountKind = CountKindView.AsManyAsCan, Kind = "permanent to untap",
        });

        Assert.Contains("untap restrictions allow", chooser.Asked[0].Heading, StringComparison.Ordinal);
        Assert.DoesNotContain("untap 3", chooser.Asked[0].Heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_soulbond_pairing_says_the_pair_forms_and_its_bonus_applies_at_once()
    {
        // Soulbond (CR 702.95a-b): the creature chosen becomes paired as the ability resolves, and what the soulbond card's text
        // gives "each of those creatures" applies from then on - not later, and not to nothing.
        var chooser = new ScriptedChooser([0]);
        ObjectView lookout = In(Card(9, "Tandem Lookout", "{2}{U}"), ZoneKindView.Battlefield, Me);
        ObjectView bear = In(Card(3, "Grizzly Bears", "{1}{G}"), ZoneKindView.Battlefield, Me);
        new Decisions(chooser).Answer(Seated(lookout, bear), new ChooseCardsPromptMessage
        {
            Player = Me, Source = lookout.Handle, Purpose = CardChoicePurposeView.Pair,
            Cards = [bear.Handle], Verdict = new() { Addable = [bear.Handle], Complete = true },
            Count = 1, CountKind = CountKindView.UpTo,
        });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("has soulbond: you may pair it", heading, StringComparison.Ordinal);
        Assert.Contains("become paired as this ability resolves", heading, StringComparison.Ordinal);
        Assert.Contains("applies to both at once", heading, StringComparison.Ordinal);
        Assert.DoesNotContain("Nothing happens", heading, StringComparison.Ordinal);
    }

    private static string CountersHeading(string counter, params ObjectView[] offered)
    {
        var chooser = new ScriptedChooser([0]);
        new Decisions(chooser).Answer(Seated(offered), new ChooseCardsPromptMessage
        {
            Player = Me, Source = Handle(9), Purpose = CardChoicePurposeView.PutCounters,
            Cards = [.. offered.Select(card => card.Handle)],
            Verdict = new() { Addable = [.. offered.Select(card => card.Handle)] },
            Count = 1, Kind = "creature", Counter = counter, CounterCount = 1,
        });
        return chooser.Asked[0].Heading;
    }

    [Fact]
    public void Counters_put_on_an_opponents_creature_are_not_said_to_go_on_ones_you_control()
    {
        // Crashing Wave distributes stun counters among tapped creatures its controller's opponents control: the creatures
        // offered are the opponent's, and a counter that harms goes on the one most worth weakening, not the one to spare.
        string stun = CountersHeading("stun", Creature(3, "Llanowar Elves", 1, 1, Them), Creature(4, "Grizzly Bears", 2, 2, Them));
        Assert.Contains("choose one creature Opponent controls to put a stun counter on", stun, StringComparison.Ordinal);
        Assert.Contains("which harm it, so choose the one you most want weakened", stun, StringComparison.Ordinal);
        Assert.DoesNotContain("you control", stun, StringComparison.Ordinal);
        Assert.DoesNotContain("best spare", stun, StringComparison.Ordinal);

        // Forgotten Ancient moves +1/+1 counters onto other creatures of any player's.
        string mixed = CountersHeading("+1/+1", Creature(3, "Llanowar Elves", 1, 1, Me), Creature(4, "Grizzly Bears", 2, 2, Them));
        Assert.Contains("choose one creature any player controls (the board says whose each is) to put a +1/+1 counter on", mixed, StringComparison.Ordinal);
        Assert.Contains("one of yours they help most, or else an opponent's they help least", mixed, StringComparison.Ordinal);
        Assert.DoesNotContain("you control", mixed, StringComparison.Ordinal);
    }

    [Fact]
    public void Counters_put_on_your_own_creature_keep_their_harm_or_help_hint()
    {
        string help = CountersHeading("+1/+1", Creature(3, "Llanowar Elves", 1, 1, Me), Creature(4, "Grizzly Bears", 2, 2, Me));
        Assert.Contains("choose one creature you control to put a +1/+1 counter on", help, StringComparison.Ordinal);
        Assert.Contains("so choose the one they help most", help, StringComparison.Ordinal);

        string harm = CountersHeading("-1/-1", Creature(3, "Llanowar Elves", 1, 1, Me), Creature(4, "Grizzly Bears", 2, 2, Me));
        Assert.Contains("which harm it, so choose the one you can best spare", harm, StringComparison.Ordinal);
    }

    private static ObjectView In(ObjectView card, ZoneKindView zone, int owner)
    {
        card.Zone = zone;
        card.ZoneOwner = owner;
        return card;
    }

    [Fact]
    public void A_flashback_cast_names_the_graveyard_and_the_cost_the_engine_gives_it()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView looting = In(Card(2, "Faithless Looting", "{R}", "Draw two cards."), ZoneKindView.Graveyard, Me);

        new Decisions(chooser).Answer(
            Seated(looting),
            new PriorityPromptMessage
            {
                Player = Me,
                Options =
                [
                    new() { Kind = ActionKindView.CastSpell, Source = Handle(2), Affordable = true, AbilityIndex = 0, Description = "Flashback {R}" },
                ],
            });

        string row = chooser.Asked[0].Choices[0];
        Assert.Contains("from your graveyard", row, StringComparison.Ordinal);
        Assert.Contains("(Flashback {R})", row, StringComparison.Ordinal);
    }

    [Fact]
    public void A_commanders_cast_names_the_command_zone_and_the_total_the_tax_makes()
    {
        // A commander cast from the command zone before costs {2} more for each time (CR 903.8): the engine's row says the
        // total, and the model is told it beside the printed cost.
        var chooser = new ScriptedChooser([0]);
        ObjectView valki = In(Card(2, "Valki, God of Lies", "{1}{B}"), ZoneKindView.Command, Me);

        new Decisions(chooser).Answer(
            Seated(valki),
            new PriorityPromptMessage
            {
                Player = Me,
                Options = [new() { Kind = ActionKindView.CastSpell, Source = Handle(2), Affordable = true, Description = "costs {3}{B}" }],
            });

        string row = chooser.Asked[0].Choices[0];
        Assert.Contains("from the command zone for {1}{B} (costs {3}{B})", row, StringComparison.Ordinal);
    }

    /// <summary>The question an X announcement asks of <paramref name="card"/>, paying for what <paramref name="paysFor"/> says.</summary>
    private static string XHeading(ObjectView card, string paysFor)
    {
        var chooser = new ScriptedChooser([0]);
        new Decisions(chooser).Answer(Seated(card), new PayCostsPromptMessage
        {
            Player = Me, Spell = card.Handle, Total = "{X}{B}", HasX = true, AnnouncesXOrKicks = true,
            MostAffordable = 2, MostAnnounced = 2, PaysFor = paysFor,
            Options = [new() { Kind = ActionKindView.ConfirmCasting }, new() { Kind = ActionKindView.CancelCasting }],
        });
        return chooser.Asked[0].Heading;
    }

    [Fact]
    public void An_abilitys_x_is_asked_of_an_activation_not_a_cast()
    {
        // Krumar Initiate's "{X}{B}, {T}, Pay X life" (CR 602.2b): X is announced as the ability is activated.
        ObjectView krumar = In(Card(2, "Krumar Initiate", "{1}{B}"), ZoneKindView.Battlefield, Me);

        Assert.StartsWith("You are activating an ability of Krumar Initiate", XHeading(krumar, PaysForKinds.Activation), StringComparison.Ordinal);
        Assert.EndsWith("How large is X?", XHeading(krumar, PaysForKinds.Activation), StringComparison.Ordinal);
        Assert.StartsWith("You are casting Krumar Initiate", XHeading(krumar, PaysForKinds.Cast), StringComparison.Ordinal);
    }

    [Fact]
    public void A_disguise_x_is_asked_of_turning_it_face_up_not_a_cast()
    {
        // Aurelia's Vindicator's "Disguise {X}{3}{W}" (CR 116.2b, 702.168d): X is announced as it is turned face up, a special
        // action; nothing is cast. The seat turning it up knows what it is, and only that seat is asked.
        ObjectView vindicator = In(Card(2, "Aurelia's Vindicator", "{3}{W}{W}"), ZoneKindView.Battlefield, Me);
        vindicator.Name = string.Empty;
        vindicator.FaceDown = true;
        vindicator.FaceDownName = "Aurelia's Vindicator";

        string heading = XHeading(vindicator, PaysForKinds.TurnFaceUp);

        Assert.StartsWith("You are turning a face-down permanent (really Aurelia's Vindicator)", heading, StringComparison.Ordinal);
        Assert.EndsWith("face up. How large is X?", heading, StringComparison.Ordinal);
        Assert.DoesNotContain("casting", heading, StringComparison.Ordinal);

        // Cast face down, the same card is a spell on the stack (CR 708.4), and named so.
        ObjectView spell = In(Card(3, "Aurelia's Vindicator", "{3}{W}{W}"), ZoneKindView.Stack, Me);
        spell.Name = string.Empty;
        spell.FaceDown = true;
        spell.FaceDownName = "Aurelia's Vindicator";
        Assert.StartsWith("You are casting a face-down spell (really Aurelia's Vindicator)", XHeading(spell, PaysForKinds.Cast), StringComparison.Ordinal);
    }

    [Fact]
    public void An_alternative_cost_is_named_by_its_own_text()
    {
        var chooser = new ScriptedChooser([0]);

        new Decisions(chooser).Answer(
            Seated(Card(2, "Reanimate", "{B}", "Put target creature card from a graveyard onto the battlefield.")),
            new PriorityPromptMessage
            {
                Player = Me,
                Options =
                [
                    new() { Kind = ActionKindView.CastSpell, Source = Handle(2), Affordable = true, AbilityIndex = 1, Description = "Flashback {2}{R}, Discard a card" },
                ],
            });

        Assert.Contains("by an alternative cost (Flashback {2}{R}, Discard a card)", chooser.Asked[0].Choices[0], StringComparison.Ordinal);
    }

    [Fact]
    public void An_exile_says_where_the_cards_are_not_that_they_are_in_a_hand()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView elves = Creature(3, "Llanowar Elves", 1, 1, Them);
        ObjectView ornithopter = In(Card(4, "Ornithopter", "{0}"), ZoneKindView.Graveyard, Them);

        new Decisions(chooser).Answer(
            Seated(elves, ornithopter),
            new ChooseCardsPromptMessage
            {
                Player = Me,
                Source = Handle(9),
                Purpose = CardChoicePurposeView.Exile,
                Cards = [Handle(3), Handle(4)],
                Verdict = new() { Addable = [Handle(3), Handle(4)] },
                Count = 1,
            });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("the battlefield", heading, StringComparison.Ordinal);
        Assert.Contains("Opponent's graveyard", heading, StringComparison.Ordinal);
        Assert.DoesNotContain("hand", heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_choice_of_a_card_to_play_does_not_say_it_is_free()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView bolt = In(Card(3, "Lightning Bolt", "{R}"), ZoneKindView.Exile, Me);
        ObjectView island = In(Card(4, "Island", "{0}"), ZoneKindView.Exile, Me);

        new Decisions(chooser).Answer(
            Seated(bolt, island),
            new ChooseCardsPromptMessage
            {
                Player = Me,
                Source = Handle(9),
                Purpose = CardChoicePurposeView.Play,
                Cards = [Handle(3), Handle(4)],
                Verdict = new() { Addable = [Handle(3), Handle(4)] },
                Count = 1,
            });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("you may play this turn", heading, StringComparison.Ordinal);
        Assert.DoesNotContain("without paying", heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_free_cast_of_copies_says_copies_free_and_what_is_left_of_the_budget()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView giant = In(Card(3, "Bonecrusher Giant", "{2}{R}"), ZoneKindView.Exile, Me);

        new Decisions(chooser).Answer(
            Seated(giant),
            new ChooseCardsPromptMessage
            {
                Player = Me,
                Source = Handle(9),
                Purpose = CardChoicePurposeView.CastCopyFreeWithin,
                Cards = [Handle(3), Handle(4)],
                Verdict = new() { Addable = [Handle(3)] },
                Count = 1,
                CountKind = CountKindView.UpTo,
                MaximumManaValue = 4,
            });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("copy", heading, StringComparison.Ordinal);
        Assert.Contains("from exile", heading, StringComparison.Ordinal);
        Assert.Contains("without paying", heading, StringComparison.Ordinal);
        Assert.Contains("at most 4", heading, StringComparison.Ordinal);
        Assert.DoesNotContain("graveyard", heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_free_cast_of_copies_limited_by_count_says_no_mana_value_budget()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView giant = In(Card(3, "Bonecrusher Giant", "{2}{R}"), ZoneKindView.Exile, Me);

        new Decisions(chooser).Answer(
            Seated(giant),
            new ChooseCardsPromptMessage
            {
                Player = Me,
                Source = Handle(9),
                Purpose = CardChoicePurposeView.CastCopyFree,
                Cards = [Handle(3), Handle(4)],
                Verdict = new() { Addable = [Handle(3)] },
                Count = 3,
                CountKind = CountKindView.UpTo,
            });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("without paying", heading, StringComparison.Ordinal);
        Assert.DoesNotContain("mana value", heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_web_slinging_cast_says_the_creature_returned_must_be_tapped_once_the_mana_is_paid()
    {
        var chooser = new ScriptedChooser([0]);

        new Decisions(chooser).Answer(
            Seated(Card(2, "Spider-Sense", "{1}{U}", "Counter target instant spell, sorcery spell, or triggered ability.")),
            new PriorityPromptMessage
            {
                Player = Me,
                Options =
                [
                    new() { Kind = ActionKindView.CastSpell, Source = Handle(2), Affordable = true, AbilityIndex = 1, Description = "Web-slinging {U}", TappedAfterMana = true },
                ],
            });

        string row = chooser.Asked[0].Choices[0];
        Assert.Contains("by an alternative cost (Web-slinging {U}; you also return a tapped creature", row, StringComparison.Ordinal);
        Assert.Contains("a creature you tap for this mana can be the one returned", row, StringComparison.Ordinal);
    }

    /// <summary>Two As Foretolds each give a card the same cost (CR 113.2c): the model is told whose each row's is.</summary>
    [Fact]
    public void A_cost_two_permanents_of_one_name_give_says_whose_it_is()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView one = In(Card(3, "As Foretold", "{2}{U}"), ZoneKindView.Battlefield, Me);
        ObjectView other = In(Card(4, "As Foretold", "{2}{U}"), ZoneKindView.Battlefield, Me);
        var asked = new PriorityPromptMessage
        {
            Player = Me,
            Options = [.. new[] { 3, 4 }.Select(giver => new ActionOptionMessage
            {
                Kind = ActionKindView.CastSpell, Source = Handle(2), Affordable = true, AbilityIndex = 1, Description = "Once each turn", Givers = [Handle(giver)],
            })],
        };
        GameClient client = Seated([Card(2, "Memnite", "{0}"), one, other], asked);

        new Decisions(chooser).Answer(client, asked);

        Assert.Contains("This is by As Foretold #3,", chooser.Asked[0].Choices[0], StringComparison.Ordinal);
        Assert.Contains("This is by As Foretold #4,", chooser.Asked[0].Choices[1], StringComparison.Ordinal);
    }

    [Fact]
    public void A_tapped_creature_returned_for_web_slinging_is_called_a_tapped_creature()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView bears = Creature(3, "Grizzly Bears", 2, 2, Me);
        ObjectView elves = Creature(4, "Llanowar Elves", 1, 1, Me);
        bears.Tapped = true;
        elves.Tapped = true;

        new Decisions(chooser).Answer(
            Seated(bears, elves),
            new ChooseCardsPromptMessage
            {
                Player = Me,
                Source = Handle(9),
                Purpose = CardChoicePurposeView.ReturnToHand,
                Cards = [Handle(3), Handle(4)],
                Verdict = new() { Addable = [Handle(3), Handle(4)] },
                Count = 1,
                Kind = "tapped creature",
            });

        Assert.Contains("return 1 tapped creature(s) you control to their owner's hand.", chooser.Asked[0].Heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_harmonize_tap_says_up_to_one_and_that_it_takes_generic_mana_off_the_cost()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView bears = Creature(3, "Grizzly Bears", 2, 2, Me);

        new Decisions(chooser).Answer(
            Seated(bears),
            new ChooseCardsPromptMessage
            {
                Player = Me,
                Source = Handle(9),
                Purpose = CardChoicePurposeView.TapToReduce,
                Cards = [Handle(3)],
                Verdict = new() { Addable = [Handle(3)] },
                Powers = [2],
                Count = 1,
                CountKind = CountKindView.UpTo,
            });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("up to one untapped creature", heading, StringComparison.Ordinal);
        Assert.Contains("harmonize", heading, StringComparison.Ordinal);
        Assert.Contains("generic mana of the cost", heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_plot_says_the_card_becomes_plotted_and_is_cast_free_later()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView bears = Creature(3, "Grizzly Bears", 2, 2, Me);

        new Decisions(chooser).Answer(
            Seated(bears),
            new ChooseCardsPromptMessage
            {
                Player = Me,
                Source = Handle(9),
                Purpose = CardChoicePurposeView.Plot,
                Cards = [Handle(3)],
                Verdict = new() { Addable = [Handle(3)] },
                Count = 1,
                CountKind = CountKindView.UpTo,
            });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("becomes plotted", heading, StringComparison.Ordinal);
        Assert.Contains("on a later turn without paying its mana cost", heading, StringComparison.Ordinal);
        Assert.Contains("a gain, not a loss", heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_search_of_another_libraries_says_whose_and_where_the_cards_go()
    {
        var chooser = new ScriptedChooser([0]);

        new Decisions(chooser).Answer(
            Seated(Card(5, "Ornithopter", "{0}"), Card(6, "Ornithopter", "{0}")),
            new SearchLibraryPromptMessage
            {
                Player = Me,
                Owner = Them,
                Count = 2,
                CountKind = CountKindView.UpTo,
                Library = [Handle(5), Handle(6)],
                Verdict = new() { Addable = [Handle(5), Handle(6)] },
                Destination = SearchDestinationView.Exile,
            });

        string heading = chooser.Asked[0].Heading;
        Assert.Contains("Opponent's library", heading, StringComparison.Ordinal);
        Assert.Contains("to go to exile", heading, StringComparison.Ordinal);
        Assert.DoesNotContain("your hand", heading, StringComparison.Ordinal);
        // The library alone: no card needs to say which zone it is in.
        Assert.DoesNotContain("(in ", chooser.Asked[0].Choices[0], StringComparison.Ordinal);
    }

    [Fact]
    public void A_search_of_a_graveyard_hand_and_library_names_the_zones_and_where_each_card_is()
    {
        // The Stone Brain, Necromentia: one search of the opponent's three zones, and where a card is found can matter (a
        // card is drawn for each exiled from the hand).
        var chooser = new ScriptedChooser([0]);

        new Decisions(chooser).Answer(
            Seated(
                In(Card(5, "Ornithopter", "{0}"), ZoneKindView.Graveyard, Them),
                In(Card(6, "Ornithopter", "{0}"), ZoneKindView.Hand, Them),
                In(Card(7, "Ornithopter", "{0}"), ZoneKindView.Library, Them)),
            new SearchLibraryPromptMessage
            {
                Player = Me,
                Owner = Them,
                Count = 4,
                CountKind = CountKindView.UpTo,
                Library = [Handle(5), Handle(6), Handle(7)],
                Verdict = new() { Addable = [Handle(5), Handle(6), Handle(7)] },
                Destination = SearchDestinationView.Exile,
                Zones = [ZoneKindView.Graveyard, ZoneKindView.Hand, ZoneKindView.Library],
            });

        Question asked = chooser.Asked[0];
        Assert.Contains("searching Opponent's graveyard, hand and library", asked.Heading, StringComparison.Ordinal);
        Assert.EndsWith("(in Opponent's graveyard)", asked.Choices[0], StringComparison.Ordinal);
        Assert.EndsWith("(in Opponent's hand)", asked.Choices[1], StringComparison.Ordinal);
        Assert.EndsWith("(in Opponent's library)", asked.Choices[2], StringComparison.Ordinal);
    }

    [Fact]
    public void A_card_found_outside_the_game_says_so()
    {
        // Turtles Forever: "Search your library and/or outside the game".
        var chooser = new ScriptedChooser([0]);

        new Decisions(chooser).Answer(
            Seated(In(Card(5, "Leonardo", "{2}"), ZoneKindView.Sideboard, Me), In(Card(6, "Raphael", "{2}"), ZoneKindView.Library, Me)),
            new SearchLibraryPromptMessage
            {
                Player = Me,
                Owner = Me,
                Count = 4,
                CountKind = CountKindView.UpTo,
                Library = [Handle(5), Handle(6)],
                Verdict = new() { Addable = [Handle(5), Handle(6)] },
                Destination = SearchDestinationView.Hand,
                Zones = [ZoneKindView.Sideboard, ZoneKindView.Library],
            });

        Question asked = chooser.Asked[0];
        Assert.Contains("searching your library and outside the game", asked.Heading, StringComparison.Ordinal);
        Assert.EndsWith(" (outside the game)", asked.Choices[0], StringComparison.Ordinal);
        Assert.EndsWith("(in your library)", asked.Choices[1], StringComparison.Ordinal);
    }

    [Fact]
    public void A_free_cast_a_paradigm_copy_and_a_madness_cast_are_told_apart()
    {
        string Asking(string verb, int amount)
        {
            var chooser = new ScriptedChooser([0]);
            new Decisions(chooser).Answer(
                Seated(In(Card(3, "Germination Practicum", "{3}{G}{G}"), ZoneKindView.Exile, Me)),
                new MayPromptMessage { Player = Me, Source = Handle(3), Verb = verb, Amount = amount });
            return chooser.Asked[0].Heading;
        }

        Assert.Contains("without paying its mana cost", Asking("CastDuringResolution", 1), StringComparison.Ordinal);
        Assert.Contains("paying all its costs", Asking("CastDuringResolution", 0), StringComparison.Ordinal);
        Assert.Contains("a copy of it without paying", Asking("CastCopyWithoutPaying", 0), StringComparison.Ordinal);
        Assert.Contains("madness cost", Asking("CastForMadnessCost", 0), StringComparison.Ordinal);
    }

    [Fact]
    public void A_target_slot_is_told_what_it_is_for_with_the_opponent_named()
    {
        var chooser = new ScriptedChooser([0]);
        ObjectView ornithopter = Creature(3, "Ornithopter", 0, 2, Them);

        new Decisions(chooser).Answer(
            Seated(ornithopter),
            new ChooseTargetPromptMessage
            {
                Player = Me,
                Ability = Handle(9),
                Candidates = [new() { Object = Handle(3) }],
                Optional = true,
                Count = 1,
                Text = "Return up to one target artifact or creature {player} controls to its owner's hand",
                ForPlayer = Them,
            });

        Assert.Contains("controls to its owner's hand", chooser.Asked[0].Heading, StringComparison.Ordinal);
        Assert.Contains("Opponent controls", chooser.Asked[0].Heading, StringComparison.Ordinal);
    }

    [Fact]
    public void New_targets_name_the_ability_on_the_stack_by_its_own_tag_and_choosing_none_keeps_the_target()
    {
        // Two activations of one creature's ability on the stack (CR 115.7d): the one being retargeted is named by its own tag,
        // not by its source's, and the answer of no new target keeps the one it has.
        var chooser = new ScriptedChooser([1]);
        ObjectView source = Creature(3, "Prodigal Pyromancer", 1, 1);
        ObjectView lower = In(Card(11, "Prodigal Pyromancer"), ZoneKindView.Stack, 0);
        lower.Kind = ObjectKindView.AbilityOnStack;
        ObjectView upper = In(Card(12, "Prodigal Pyromancer"), ZoneKindView.Stack, 0);
        upper.Kind = ObjectKindView.AbilityOnStack;
        ObjectView ornithopter = Creature(4, "Ornithopter", 0, 2, Them);

        AnswerPayload answer = new Decisions(chooser).Answer(
            Seated(source, lower, upper, ornithopter),
            new ChooseTargetPromptMessage
            {
                Player = Me,
                Source = Handle(3),
                Ability = Handle(11),
                Candidates = [new() { Object = Handle(4) }],
                Optional = true,
                Count = 1,
                KeepOriginal = true,
                Text = "Target 1 (Bot 2). Choose a new target or none to keep the current one.",
            });

        Assert.Contains("New targets for Prodigal Pyromancer #11", chooser.Asked[0].Heading, StringComparison.Ordinal);
        Assert.Equal("Keep its current target.", chooser.Asked[0].Choices[^1]);
        Assert.Empty(Assert.IsType<TargetsChosenAnswer>(answer).Targets);
    }

    [Theory]
    [InlineData(CopyOfView.Spell, "New targets for the copy of Lightning Bolt #11")]
    [InlineData(CopyOfView.ActivatedAbility, "New targets for the copy of the activated ability of Lightning Bolt #11")]
    [InlineData(CopyOfView.TriggeredAbility, "New targets for the copy of the triggered ability of Lightning Bolt #11")]
    public void New_targets_for_a_copy_being_made_are_the_copys_not_the_originals(CopyOfView copyOf, string heading)
    {
        // Twincast copying a Lightning Bolt (CR 707.10c): the prompt names the Bolt it copies, and the targets chosen are the
        // copy's, which is on no stack yet - never "New targets for Lightning Bolt #11".
        var chooser = new ScriptedChooser([1]);
        ObjectView bolt = In(Card(11, "Lightning Bolt"), ZoneKindView.Stack, 0);
        ObjectView ornithopter = Creature(4, "Ornithopter", 0, 2, Them);

        new Decisions(chooser).Answer(
            Seated(bolt, ornithopter),
            new ChooseTargetPromptMessage
            {
                Player = Me,
                Source = Handle(11),
                Ability = Handle(11),
                Candidates = [new() { Object = Handle(4) }],
                Optional = true,
                Count = 1,
                KeepOriginal = true,
                CopyOf = copyOf,
                Text = "Target 1 (Bot 2). Choose a new target for the copy, or none to keep the one it copied.",
            });

        Assert.Contains(heading, chooser.Asked[0].Heading, StringComparison.Ordinal);
    }

    [Fact]
    public void A_choice_of_faces_is_asked_as_faces_with_the_costs_the_engine_lists()
    {
        var chooser = new ScriptedChooser([1]);

        AnswerPayload answer = new Decisions(chooser).Answer(
            Seated(In(Card(3, "Bonecrusher Giant", "{2}{R}"), ZoneKindView.Exile, Me)),
            new ChooseModesPromptMessage
            {
                Player = Me,
                Source = Handle(3),
                Heading = "Choose which face to cast",
                Modes = ["Bonecrusher Giant {2}{R}", "Stomp {1}{R}"],
                Texts = ["Whenever this creature becomes the target of a spell, it deals 2 damage to that spell's controller.", "Stomp deals 2 damage to any target."],
                Detail = "Only the face you choose is cast, with its own cost and mana value",
                Eligible = [0, 1],
                Count = 1,
            });

        Assert.Equal([1], Assert.IsType<ModesChosenAnswer>(answer).Modes);
        Assert.Contains("Choose which face to cast", chooser.Asked[0].Heading, StringComparison.Ordinal);
        Assert.Contains("Only the face you choose", chooser.Asked[0].Note, StringComparison.Ordinal);
        Assert.Equal(["Bonecrusher Giant {2}{R}", "Stomp {1}{R}"], chooser.Asked[0].Choices);
    }
}
