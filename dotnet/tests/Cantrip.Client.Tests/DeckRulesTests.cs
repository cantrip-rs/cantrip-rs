using Cantrip.Decks;
using Cantrip.Protocol;
using Xunit;

namespace Cantrip.Client.Tests;

/// <summary>
/// Whether a constructed deck is legal for its format, and what is wrong with one that is not: sizes, copies and each
/// card's place in the format, and for Commander its commanders - who may be one, who may be paired, and the color
/// identity they hold the deck to.
/// </summary>
public sealed class DeckRulesTests
{
    private static readonly string[] Formats = [.. DeckFormat.All.Select(format => format.Key)];

    private static CatalogCard Card(
        string name,
        CardTypeView type = CardTypeView.Creature,
        string text = "",
        bool legendary = false,
        bool basic = false,
        string[]? subtypes = null,
        ColorView[]? identity = null,
        Dictionary<string, string>? legalities = null,
        int? power = null,
        int? toughness = null)
    {
        var view = new ObjectView { Name = name, CardId = name, CardTypes = [type], OracleText = text, Subtypes = [.. subtypes ?? []], Power = power, Toughness = toughness };
        if (legendary) view.Supertypes.Add(SupertypeView.Legendary);
        if (basic) view.Supertypes.Add(SupertypeView.Basic);
        return new CatalogCard
        {
            Card = view,
            Identity = [.. identity ?? []],
            Legalities = legalities ?? Formats.ToDictionary(format => format, _ => Legality.Legal),
        };
    }

    private static Dictionary<string, CatalogCard> Catalog(params CatalogCard[] cards) => cards.ToDictionary(card => card.Name, StringComparer.Ordinal);

    private static SavedDeck Deck(string format, IEnumerable<DeckEntry> main, IEnumerable<DeckEntry>? side = null, IEnumerable<DeckEntry>? commanders = null) => new()
    {
        Name = "Test",
        Format = format,
        Main = [.. main],
        Side = [.. side ?? []],
        Commanders = [.. commanders ?? []],
    };

    private static readonly CatalogCard Bear = Card("Grizzly Bears", identity: [ColorView.Green]);
    private static readonly CatalogCard Forest = Card("Forest", CardTypeView.Land, basic: true, identity: [ColorView.Green]);
    private static readonly CatalogCard Bolt = Card("Lightning Bolt", CardTypeView.Instant, identity: [ColorView.Red]);

    /// <summary>Sixty cards: four Grizzly Bears and fifty-six Forests.</summary>
    private static List<DeckEntry> Sixty() => [new("Grizzly Bears", 4), new("Forest", 56)];

    [Fact]
    public void A_constructed_deck_is_sixty_cards_or_more_with_a_sideboard_of_fifteen_at_most()
    {
        Dictionary<string, CatalogCard> cards = Catalog(Bear, Forest, Bolt);
        Assert.Empty(DeckRules.Problems(Deck("modern", Sixty()), cards));
        Assert.Empty(DeckRules.Problems(Deck("modern", [new("Forest", 200)], [new("Lightning Bolt", 4), new("Forest", 11)]), cards));

        Assert.Contains("A Modern deck is at least 60 cards: this one is 59.", DeckRules.Problems(Deck("modern", [new("Grizzly Bears", 4), new("Forest", 55)]), cards));
        Assert.Contains("A sideboard is at most 15 cards, its companion included: this one is 16.", DeckRules.Problems(Deck("modern", Sixty(), [new("Forest", 16)]), cards));
    }

    [Fact]
    public void Four_copies_count_across_the_deck_and_its_sideboard_and_basic_lands_are_any_number()
    {
        Dictionary<string, CatalogCard> cards = Catalog(Bear, Forest);
        Assert.Contains(
            "Grizzly Bears: 5 copies, more than the 4 a Standard deck may have.",
            DeckRules.Problems(Deck("standard", Sixty(), [new("Grizzly Bears", 1)]), cards));
        Assert.Empty(DeckRules.Problems(Deck("standard", [new("Forest", 60)]), cards));
    }

    [Fact]
    public void A_card_that_says_how_many_a_deck_can_have_is_held_to_that_and_not_to_four()
    {
        CatalogCard rats = Card("Relentless Rats", text: "A deck can have any number of cards named Relentless Rats.");
        CatalogCard dwarves = Card("Seven Dwarves", text: "Seven Dwarves gets +1/+1 for each other creature named Seven Dwarves you control.\nA deck can have up to seven cards named Seven Dwarves.");
        CatalogCard wraiths = Card("Nazgûl", text: "Deathtouch\nA deck can have up to nine cards named Nazgûl.");
        Dictionary<string, CatalogCard> cards = Catalog(rats, dwarves, wraiths, Forest);

        Assert.Empty(DeckRules.Problems(Deck("legacy", [new("Relentless Rats", 30), new("Seven Dwarves", 7), new("Forest", 23)]), cards));
        Assert.Contains("Seven Dwarves: 8 copies, more than the 7 a Legacy deck may have.",
            DeckRules.Problems(Deck("legacy", [new("Seven Dwarves", 8), new("Forest", 52)]), cards));
        Assert.Equal(7, DeckRules.MostCopies(dwarves, DeckFormat.Find("commander")!));

        Assert.Empty(DeckRules.Problems(Deck("legacy", [new("Nazgûl", 9), new("Forest", 51)]), cards));
        Assert.Contains("Nazgûl: 10 copies, more than the 9 a Legacy deck may have.",
            DeckRules.Problems(Deck("legacy", [new("Nazgûl", 10), new("Forest", 50)]), cards));
        Assert.Equal(9, DeckRules.MostCopies(wraiths, DeckFormat.Find("commander")!));
    }

    [Fact]
    public void A_banned_card_or_one_not_legal_in_the_format_is_said_and_a_restricted_one_is_one_copy()
    {
        Dictionary<string, string> legalities = Formats.ToDictionary(format => format, _ => Legality.Legal);
        legalities["vintage"] = Legality.Restricted;
        legalities["legacy"] = Legality.Banned;
        legalities["modern"] = Legality.NotLegal;
        CatalogCard recall = Card("Ancestral Recall", CardTypeView.Instant, legalities: legalities);
        Dictionary<string, CatalogCard> cards = Catalog(recall, Forest);

        Assert.Empty(DeckRules.Problems(Deck("vintage", [new("Ancestral Recall", 1), new("Forest", 59)]), cards));
        Assert.Contains("Ancestral Recall is restricted in Vintage: one copy at most, not 2.",
            DeckRules.Problems(Deck("vintage", [new("Ancestral Recall", 1), new("Forest", 59)], [new("Ancestral Recall", 1)]), cards));
        Assert.Contains("Ancestral Recall is banned in Legacy.", DeckRules.Problems(Deck("legacy", [new("Ancestral Recall", 1), new("Forest", 59)]), cards));
        Assert.Contains("Ancestral Recall is not legal in Modern.", DeckRules.Problems(Deck("modern", [new("Ancestral Recall", 1), new("Forest", 59)]), cards));
    }

    [Fact]
    public void A_card_the_catalog_has_not_is_one_the_engine_does_not_play_and_an_unknown_format_is_said()
    {
        Assert.Contains("Black Lotus is not a card the engine plays.", DeckRules.Problems(Deck("vintage", [new("Black Lotus", 1), new("Forest", 59)]), Catalog(Forest)));
        Assert.Equal(["\"pauper\" is not a format a deck is built for."], DeckRules.Problems(Deck("pauper", Sixty()), Catalog(Bear, Forest)));
    }

    private static readonly CatalogCard Omnath = Card("Omnath, Locus of Mana", legendary: true, identity: [ColorView.Green]);

    [Fact]
    public void A_Commander_deck_is_a_hundred_cards_with_its_commander_one_of_each_but_basic_lands_and_no_sideboard()
    {
        CatalogCard elf = Card("Llanowar Elves", identity: [ColorView.Green]);
        Dictionary<string, CatalogCard> cards = Catalog(Omnath, Bear, elf, Forest);
        List<DeckEntry> commander = [new("Omnath, Locus of Mana", 1)];

        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Grizzly Bears", 1), new("Llanowar Elves", 1), new("Forest", 97)], commanders: commander), cards));
        Assert.Contains("A Commander deck is exactly 100 cards with its commander: this one is 101.",
            DeckRules.Problems(Deck("commander", [new("Grizzly Bears", 1), new("Llanowar Elves", 1), new("Forest", 98)], commanders: commander), cards));
        Assert.Contains("Grizzly Bears: 2 copies, more than the 1 a Commander deck may have.",
            DeckRules.Problems(Deck("commander", [new("Grizzly Bears", 2), new("Forest", 97)], commanders: commander), cards));
        Assert.Contains("A Commander deck has no sideboard, but for its companion.",
            DeckRules.Problems(Deck("commander", [new("Grizzly Bears", 1), new("Forest", 98)], [new("Llanowar Elves", 1)], commander), cards));
    }

    private static readonly CatalogCard Lurrus = Card("Lurrus of the Dream-Den", legendary: true, identity: [ColorView.White, ColorView.Black],
        text: "Companion — Each permanent card in your starting deck has mana value 2 or less. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)\nLifelink");

    /// <summary>A Doctor's companion is a partner ability (CR 702.124m), not companion (CR 702.139a).</summary>
    private static readonly CatalogCard Rose = Card("Rose Tyler", legendary: true, identity: [ColorView.White],
        text: "Doctor's companion (You can have two commanders if the other is the Doctor.)");

    /// <summary>
    /// Companion (CR 702.139a) is read from a line of the rules text, and a Doctor's companion is not it. The deck's companion
    /// is a card of its sideboard in a column of its own: it counts toward the sideboard's fifteen and the copies of its name,
    /// must have companion, and the deck must fulfil its condition as the rules engine judges it (passed in) - otherwise it
    /// is a problem, for the server refuses such a deck. In Commander it is the one card outside the hundred, and the deck
    /// the condition is judged by has the commanders in it (CR 702.139b).
    /// </summary>
    [Fact]
    public void A_companion_must_have_companion_and_a_deck_that_fulfils_its_condition()
    {
        Assert.True(DeckRules.HasCompanion(Lurrus));
        Assert.False(DeckRules.HasCompanion(Rose));
        Assert.False(DeckRules.HasCompanion(Bolt));

        Dictionary<string, CatalogCard> cards = Catalog(Omnath, Bear, Forest, Lurrus, Rose, Bolt);
        SavedDeck With(string format, List<DeckEntry> main, string companion, List<DeckEntry>? side = null, List<DeckEntry>? commanders = null)
        {
            SavedDeck deck = Deck(format, main, side, commanders);
            deck.Companion = companion;
            return deck;
        }

        SavedDeck modern = With("modern", Sixty(), "Lurrus of the Dream-Den");
        Assert.Empty(DeckRules.Problems(modern, cards));
        Assert.Empty(DeckRules.Problems(modern, cards, companionFulfilled: true));
        Assert.Equal(["Lurrus of the Dream-Den can't be the deck's companion: the deck doesn't fulfil its companion condition."],
            DeckRules.Problems(modern, cards, companionFulfilled: false));
        Assert.Equal(["Rose Tyler has no companion ability, so it can't be the deck's companion."],
            DeckRules.Problems(With("modern", Sixty(), "Rose Tyler"), cards));
        Assert.Equal(["A sideboard is at most 15 cards, its companion included: this one is 16."],
            DeckRules.Problems(With("modern", Sixty(), "Lurrus of the Dream-Den", [new("Forest", 15)]), cards));
        Assert.Equal(["Lurrus of the Dream-Den: 5 copies, more than the 4 a Modern deck may have."],
            DeckRules.Problems(With("modern", [.. Sixty(), new("Lurrus of the Dream-Den", 4)], "Lurrus of the Dream-Den"), cards));

        List<DeckEntry> commander = [new("Omnath, Locus of Mana", 1)];
        SavedDeck hundred = With("commander", [new("Grizzly Bears", 1), new("Forest", 98)], "Lurrus of the Dream-Den", commanders: commander);
        Assert.Contains("A Commander deck has no sideboard, but for its companion.",
            DeckRules.Problems(With("commander", [new("Grizzly Bears", 1), new("Forest", 98)], "Lurrus of the Dream-Den", [new("Lightning Bolt", 1)], commander), cards));
        Assert.Equal(["Omnath, Locus of Mana", "Grizzly Bears", .. Enumerable.Repeat("Forest", 98)], DeckRules.StartingDeck(hundred));
        // Lurrus is white and black; a green commander's deck can't have it as its companion.
        Assert.Contains("The companion Lurrus of the Dream-Den is outside the commander's color identity.", DeckRules.Problems(hundred, cards));
    }

    /// <summary>
    /// Limited (CR 100.2b): at least the event's minimum, no limit to copies or the sideboard, and no format's legality - the
    /// cards are the pool's - but the same companion rule.
    /// </summary>
    [Fact]
    public void A_Limited_deck_is_held_to_its_minimum_and_its_companion_alone()
    {
        Dictionary<string, CatalogCard> cards = Catalog(Bear, Forest, Lurrus,
            Card("Banned Bear", legalities: Formats.ToDictionary(format => format, _ => Legality.Banned)));
        SavedDeck deck = Deck(DeckFormat.LimitedKey, [new("Grizzly Bears", 9), new("Banned Bear", 6), new("Forest", 25)], [new("Grizzly Bears", 30)]);
        Assert.Empty(DeckRules.Problems(deck, DeckFormat.Limited(40), cards));
        Assert.Equal(["A Limited deck is at least 41 cards: this one is 40."], DeckRules.Problems(deck, DeckFormat.Limited(41), cards));
        deck.Companion = "Lurrus of the Dream-Den";
        Assert.Equal(["Lurrus of the Dream-Den can't be the deck's companion: the deck doesn't fulfil its companion condition."],
            DeckRules.Problems(deck, DeckFormat.Limited(40), cards, companionFulfilled: false));
    }

    [Fact]
    public void Every_card_of_a_Commander_deck_is_within_its_commanders_color_identity()
    {
        Dictionary<string, CatalogCard> cards = Catalog(Omnath, Bolt, Forest);
        Assert.Contains("Lightning Bolt is outside the commander's color identity.",
            DeckRules.Problems(Deck("commander", [new("Lightning Bolt", 1), new("Forest", 98)], commanders: [new("Omnath, Locus of Mana", 1)]), cards));

        HashSet<ColorView> identity = DeckRules.IdentityOf([Omnath]);
        Assert.True(DeckRules.Fits(Forest, DeckFormat.Find("commander")!, identity));
        Assert.False(DeckRules.Fits(Bolt, DeckFormat.Find("commander")!, identity));
        Assert.True(DeckRules.Fits(Bolt, DeckFormat.Find("commander")!, null));
    }

    [Fact]
    public void A_commander_that_says_so_lets_in_cards_of_any_color_identity_and_any_basic_land()
    {
        CatalogCard maular = Card("Maular", legendary: true, identity: [ColorView.Green],
            text: "Rulebreaker — A deck with this commander can have creature cards with mana value 7 or greater of any color identity and any basic land cards.");
        CatalogCard seven = Card("Big Red", identity: [ColorView.Red]);
        seven.Card.ManaValue = 7;
        CatalogCard six = Card("Red Six", identity: [ColorView.Red]);
        six.Card.ManaValue = 6;
        CatalogCard mountain = Card("Mountain", CardTypeView.Land, basic: true, identity: [ColorView.Red]);
        Dictionary<string, CatalogCard> cards = Catalog(maular, seven, six, mountain, Bolt);

        IReadOnlyList<string> problems = DeckRules.Problems(
            Deck("commander", [new("Big Red", 1), new("Red Six", 1), new("Lightning Bolt", 1), new("Mountain", 96)], commanders: [new("Maular", 1)]), cards);

        Assert.Equal(
            ["Lightning Bolt is outside the commander's color identity.", "Red Six is outside the commander's color identity."],
            problems.Where(problem => problem.Contains("color identity", StringComparison.Ordinal)));
        HashSet<ColorView> identity = DeckRules.IdentityOf([maular]);
        DeckFormat commander = DeckFormat.Find("commander")!;
        Assert.True(DeckRules.Fits(seven, commander, identity, [maular]));
        Assert.False(DeckRules.Fits(six, commander, identity, [maular]));
        Assert.False(DeckRules.Fits(seven, commander, identity));
        // Of two commanders, the one that says so is enough, whichever it is.
        Assert.True(DeckRules.Fits(seven, commander, identity, [Omnath, maular]));
        Assert.False(DeckRules.Fits(six, commander, identity, [Omnath, maular]));
        Assert.False(DeckRules.Fits(seven, commander, identity, [Omnath]));

        CatalogCard planeswalker = Card("Aura Keeper", legendary: true, identity: [ColorView.White],
            text: "Rulebreaker — A deck with this commander can have Aura cards of any color identity and any basic land cards.");
        CatalogCard aura = Card("Red Aura", CardTypeView.Enchantment, subtypes: ["Aura"], identity: [ColorView.Red]);
        Assert.True(DeckRules.LetsIn(planeswalker, aura));
        Assert.True(DeckRules.LetsIn(planeswalker, mountain));
        Assert.False(DeckRules.LetsIn(planeswalker, Bolt));
        Assert.False(DeckRules.LetsIn(planeswalker, seven));
    }

    [Fact]
    public void A_commander_whose_color_is_chosen_lets_its_deck_have_the_cards_of_one_color_more()
    {
        CatalogCard clara = Card("Clara Oswald", legendary: true,
            text: "Impossible Girl — If Clara Oswald is your commander, choose a color before the game begins. Clara Oswald is the chosen color.\nDoctor's companion (You can have two commanders if the other is the Doctor.)");
        CatalogCard doctor = Card("The Blue Doctor", legendary: true, subtypes: ["Time Lord", "Doctor"], identity: [ColorView.Blue]);
        CatalogCard island = Card("Island", CardTypeView.Land, basic: true, identity: [ColorView.Blue]);
        CatalogCard charm = Card("Izzet Charm", CardTypeView.Instant, identity: [ColorView.Blue, ColorView.Red]);
        Dictionary<string, CatalogCard> cards = Catalog(clara, doctor, island, charm, Bolt, Forest);

        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Forest", 99)], commanders: [new("Clara Oswald", 1)]), cards));
        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Island", 99)], commanders: [new("Clara Oswald", 1)]), cards));
        // One color, not two: the card outside is the one the fewest need.
        Assert.Equal(["Lightning Bolt is outside the commander's color identity."],
            DeckRules.Problems(Deck("commander", [new("Island", 98), new("Lightning Bolt", 1)], commanders: [new("Clara Oswald", 1)]), cards));
        // Beside a Doctor it is one color more than the Doctor's.
        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Island", 96), new("Izzet Charm", 1), new("Lightning Bolt", 1)], commanders: [new("Clara Oswald", 1), new("The Blue Doctor", 1)]), cards));
        // A Doctor's own colors are no choice.
        Assert.Contains("Lightning Bolt is outside the commander's color identity.",
            DeckRules.Problems(Deck("commander", [new("Island", 98), new("Lightning Bolt", 1)], commanders: [new("The Blue Doctor", 1)]), cards));

        DeckFormat commander = DeckFormat.Find("commander")!;
        bool Offered(CatalogCard card, params CatalogCard[] deck) => DeckRules.IdentitiesOf([clara], deck).Any(identity => DeckRules.Fits(card, commander, identity));
        Assert.True(Offered(Bolt));
        Assert.True(Offered(Bolt, Bolt));
        Assert.False(Offered(Bolt, island));
        Assert.False(Offered(charm));
    }

    [Fact]
    public void A_Commander_deck_has_a_legal_commander_including_legendary_Vehicles_and_Spacecraft_with_stats()
    {
        CatalogCard planeswalker = Card("Teferi, Temporal Archmage", CardTypeView.Planeswalker, "Teferi, Temporal Archmage can be your commander.", legendary: true);
        CatalogCard ship = Card("Legendary Ship", CardTypeView.Artifact, legendary: true, subtypes: ["Spacecraft"], power: 4, toughness: 4);
        CatalogCard noStatsVehicle = Card("Museum Vehicle", CardTypeView.Artifact, legendary: true, subtypes: ["Vehicle"]);
        Dictionary<string, CatalogCard> cards = Catalog(Omnath, Bear, planeswalker, ship, noStatsVehicle, Forest);

        Assert.Contains("A Commander deck needs a commander.", DeckRules.Problems(Deck("commander", [new("Forest", 100)]), cards));
        Assert.Contains("Grizzly Bears can't be a commander: it is not a legendary creature or a legendary Vehicle or Spacecraft with a power and toughness box.",
            DeckRules.Problems(Deck("commander", [new("Forest", 99)], commanders: [new("Grizzly Bears", 1)]), cards));
        Assert.Contains("A deck has one commander, or two that may be paired: this one has 3.",
            DeckRules.Problems(Deck("commander", [new("Forest", 97)], commanders: [new("Omnath, Locus of Mana", 1), new("Grizzly Bears", 1), new("Teferi, Temporal Archmage", 1)]), cards));
        Assert.True(DeckRules.CanBeCommander(planeswalker));
        Assert.True(DeckRules.CanJoinCommanders(planeswalker, []));
        Assert.True(DeckRules.CanJoinCommanders(ship, []));
        Assert.False(DeckRules.CanJoinCommanders(noStatsVehicle, []));
        Assert.False(DeckRules.CanJoinCommanders(Bear, []));
    }

    [Fact]
    public void Legendary_Vehicles_and_Spacecraft_with_printed_boxes_can_be_commanders()
    {
        CatalogCard vehicle = Card("Skysovereign, Consul Flagship", CardTypeView.Artifact, legendary: true, subtypes: ["Vehicle"]);
        vehicle.Card.PrintedPower = 6;
        vehicle.Card.PrintedToughness = 5;
        Assert.True(DeckRules.CanBeCommander(vehicle));
        Assert.True(DeckRules.CanJoinCommanders(vehicle, []));

        CatalogCard spacecraft = Card("Enterprise NX-01", CardTypeView.Artifact, legendary: true, subtypes: ["Spacecraft"], identity: [ColorView.Blue]);
        spacecraft.Card.StationPt = "4/3";
        Assert.Null(spacecraft.Card.Power);
        Assert.Null(spacecraft.Card.Toughness);
        Assert.True(DeckRules.CanBeCommander(spacecraft));
        Assert.True(DeckRules.CanJoinCommanders(spacecraft, []));
        CatalogCard island = Card("Island", CardTypeView.Land, basic: true, identity: [ColorView.Blue]);
        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Island", 99)], commanders: [new(spacecraft.Name, 1)]), Catalog(spacecraft, island)));

        spacecraft.Card.StationPt = string.Empty;
        Assert.False(DeckRules.CanBeCommander(spacecraft));
        spacecraft.Card.PrintedPower = 0;
        Assert.False(DeckRules.CanBeCommander(spacecraft));
        spacecraft.Card.PrintedToughness = 0;
        Assert.True(DeckRules.CanBeCommander(spacecraft));
        spacecraft.Card.Supertypes.Clear();
        Assert.False(DeckRules.CanBeCommander(spacecraft));
        vehicle.Card.Supertypes.Clear();
        Assert.False(DeckRules.CanBeCommander(vehicle));
        Assert.False(DeckRules.CanBeCommander(Card("Legendary artifact", CardTypeView.Artifact, legendary: true)));
    }

    private static readonly CatalogCard Wilson = Card("Wilson, Refined Grizzly", text: "Choose a Background (You can have a Background as a second commander.)\nTrample, ward {2}", legendary: true, identity: [ColorView.Green]);
    private static readonly CatalogCard Background = Card("Raised by Giants", CardTypeView.Enchantment, "Commander creatures you own have base power and toughness 10/10 and are Giants in addition to their other types.", legendary: true, subtypes: ["Background"], identity: [ColorView.Green]);

    [Fact]
    public void A_Background_is_a_commander_only_beside_one_that_chooses_a_Background()
    {
        Dictionary<string, CatalogCard> cards = Catalog(Wilson, Background, Omnath, Forest);
        Assert.Contains("Raised by Giants is a Background: it is a commander only beside one that says \"Choose a Background\".",
            DeckRules.Problems(Deck("commander", [new("Forest", 99)], commanders: [new("Raised by Giants", 1)]), cards));
        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Forest", 98)], commanders: [new("Wilson, Refined Grizzly", 1), new("Raised by Giants", 1)]), cards));
        Assert.True(DeckRules.CanPair(Background, Wilson));
        Assert.False(DeckRules.CanPair(Omnath, Background));
        Assert.True(DeckRules.CanJoinCommanders(Background, [Wilson]));
        Assert.False(DeckRules.CanJoinCommanders(Background, [Omnath]));
    }

    [Fact]
    public void Two_commanders_with_partner_may_be_paired_and_partner_with_pairs_only_the_two_it_names()
    {
        CatalogCard thrasios = Card("Thrasios, Triton Hero", text: "{4}: Scry 1. Then reveal the top card of your library.\nPartner (You can have two commanders if both have partner.)", legendary: true, identity: [ColorView.Green, ColorView.Blue]);
        CatalogCard tymna = Card("Tymna the Weaver", text: "Lifelink\nPartner (You can have two commanders if both have partner.)", legendary: true, identity: [ColorView.White, ColorView.Black]);
        CatalogCard pir = Card("Pir, Imaginative Rascal", text: "Partner with Toothy, Imaginary Friend (When this creature enters, target player may put Toothy into their hand from their library, then shuffle.)\nIf one or more counters would be put on a permanent your team controls, that many plus one of each of those kinds of counters are put on that permanent instead.", legendary: true, identity: [ColorView.Green]);
        CatalogCard toothy = Card("Toothy, Imaginary Friend", text: "Partner with Pir, Imaginative Rascal (When this creature enters, target player may put Pir into their hand from their library, then shuffle.)\nWhenever you draw a card, put a +1/+1 counter on Toothy.", legendary: true, identity: [ColorView.Blue]);

        Dictionary<string, CatalogCard> cards = Catalog(thrasios, tymna, pir, toothy, Omnath, Forest);
        Assert.True(DeckRules.CanPair(thrasios, tymna));
        Assert.False(DeckRules.CanPair(thrasios, Omnath));
        Assert.True(DeckRules.CanPair(pir, toothy));
        Assert.False(DeckRules.CanPair(pir, thrasios));
        Assert.False(DeckRules.CanPair(thrasios, thrasios));
        Assert.Contains("Thrasios, Triton Hero and Omnath, Locus of Mana can't be commanders together: neither pairs with the other (partner, partner with, friends forever, choose a Background, Doctor's companion).",
            DeckRules.Problems(Deck("commander", [new("Forest", 98)], commanders: [new("Thrasios, Triton Hero", 1), new("Omnath, Locus of Mana", 1)]), cards));

        // Two commanders' identities together: a blue card in a Thrasios and Tymna deck.
        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Forest", 98)], commanders: [new("Thrasios, Triton Hero", 1), new("Tymna the Weaver", 1)]), cards));
    }

    [Fact]
    public void Friends_forever_pair_together_a_partner_kind_only_with_its_own_kind_and_a_companion_with_the_Doctor()
    {
        CatalogCard will = Card("Will the Wise", text: "Friends forever (You can have two commanders if both have friends forever.)", legendary: true);
        CatalogCard mike = Card("Mike, the Dungeon Master", text: "Friends forever (You can have two commanders if both have friends forever.)", legendary: true);
        CatalogCard survivorA = Card("Survivor A", text: "Partner—Survivors (You can have two commanders if both have this ability.)", legendary: true);
        CatalogCard survivorB = Card("Survivor B", text: "Partner—Survivors (You can have two commanders if both have this ability.)", legendary: true);
        CatalogCard father = Card("Father", text: "Partner—Father & son (You can have two commanders if both have this ability.)", legendary: true);
        CatalogCard companion = Card("Rose Tyler", text: "Doctor's companion (You can have two commanders if the other is the Doctor.)", legendary: true);
        CatalogCard doctor = Card("The Tenth Doctor", legendary: true, subtypes: ["Time Lord", "Doctor"]);
        CatalogCard human = Card("The Human Doctor", legendary: true, subtypes: ["Human", "Time Lord", "Doctor"]);

        Assert.True(DeckRules.CanPair(will, mike));
        Assert.False(DeckRules.CanPair(will, survivorA));
        Assert.True(DeckRules.CanPair(survivorA, survivorB));
        Assert.False(DeckRules.CanPair(survivorA, father));
        Assert.True(DeckRules.CanPair(companion, doctor));
        Assert.True(DeckRules.CanPair(doctor, companion));
        Assert.False(DeckRules.CanPair(companion, human));
        Assert.False(DeckRules.CanPair(companion, mike));
    }

    /// <summary>
    /// A Doctor's companion is beside a legendary creature that is a Time Lord Doctor and nothing else, and no one else, not even
    /// another companion (CR 702.124m). A card's other partner ability pairs it on its own terms (CR 702.124g).
    /// </summary>
    [Fact]
    public void A_Doctors_companion_pairs_only_with_a_legendary_Time_Lord_Doctor()
    {
        const string Line = "Doctor's companion (You can have two commanders if the other is the Doctor.)";
        CatalogCard sarah = Card("Sarah Jane Smith", text: $"Whenever you cast a historic spell, investigate. This ability triggers only once each turn.\n{Line}", legendary: true, subtypes: ["Human"], identity: [ColorView.White]);
        CatalogCard jamie = Card("Jamie McCrimmon", text: $"Trample\n{Line}", legendary: true, subtypes: ["Human", "Warrior"], identity: [ColorView.Green]);
        CatalogCard amy = Card("Amy Pond", text: $"Partner with Rory Williams (When this creature enters, target player may put Rory into their hand from their library, then shuffle.)\n{Line}", legendary: true, subtypes: ["Human"], identity: [ColorView.Red]);
        CatalogCard rory = Card("Rory Williams", text: "Partner with Amy Pond (When this creature enters, target player may put Amy into their hand from their library, then shuffle.)", legendary: true, subtypes: ["Human", "Soldier"], identity: [ColorView.Blue]);
        CatalogCard tenth = Card("The Tenth Doctor", legendary: true, subtypes: ["Time Lord", "Doctor"], identity: [ColorView.Blue, ColorView.Red]);
        CatalogCard common = Card("A Common Doctor", subtypes: ["Time Lord", "Doctor"]);
        CatalogCard statue = Card("Statue of the Doctor", CardTypeView.Artifact, legendary: true, subtypes: ["Time Lord", "Doctor"]);
        CatalogCard medic = Card("The Medic", legendary: true, subtypes: ["Human", "Doctor"]);
        CatalogCard romana = Card("Romana II", text: Line, legendary: true, subtypes: ["Time Lord"]);

        Assert.True(DeckRules.CanPair(sarah, tenth));
        Assert.True(DeckRules.CanPair(tenth, sarah));
        Assert.True(DeckRules.CanPair(amy, tenth));
        Assert.True(DeckRules.CanPair(amy, rory));
        Assert.False(DeckRules.CanPair(rory, tenth));
        Assert.False(DeckRules.CanPair(sarah, amy));
        foreach (CatalogCard other in new[] { jamie, common, statue, medic, romana, Omnath })
        {
            Assert.False(DeckRules.CanPair(sarah, other), other.Name);
            Assert.False(DeckRules.CanPair(other, sarah), other.Name);
        }

        // A deck of the two holds both their colors, and one of two companions is refused.
        CatalogCard plains = Card("Plains", CardTypeView.Land, basic: true, identity: [ColorView.White]);
        Dictionary<string, CatalogCard> cards = Catalog(sarah, jamie, tenth, plains);
        Assert.Empty(DeckRules.Problems(Deck("commander", [new("Plains", 98)], commanders: [new("The Tenth Doctor", 1), new("Sarah Jane Smith", 1)]), cards));
        Assert.Contains("Sarah Jane Smith and Jamie McCrimmon can't be commanders together: neither pairs with the other (partner, partner with, friends forever, choose a Background, Doctor's companion).",
            DeckRules.Problems(Deck("commander", [new("Plains", 98)], commanders: [new("Sarah Jane Smith", 1), new("Jamie McCrimmon", 1)]), cards));
    }

    [Fact]
    public void Only_a_Commander_deck_has_a_commander()
    {
        Assert.Contains("Only a Commander deck has a commander.",
            DeckRules.Problems(Deck("modern", Sixty(), commanders: [new("Omnath, Locus of Mana", 1)]), Catalog(Bear, Forest, Omnath)));
    }

    /// <summary>Freeform, offered in the deck editor, shows no problem with any deck: any size, any copies, any card the engine plays.</summary>
    [Fact]
    public void A_freeform_deck_has_no_problems_whatever_it_holds()
    {
        CatalogCard banned = Card("Banned Bear", legalities: Formats.ToDictionary(format => format, _ => Legality.Banned));
        Dictionary<string, CatalogCard> cards = Catalog(Bear, Forest, Bolt, banned);
        Assert.Contains(DeckFormat.Freeform, DeckFormat.All);
        Assert.Empty(DeckRules.Problems(Deck(DeckFormat.FreeformKey, [new("Grizzly Bears", 10), new("Banned Bear", 1)], [new("Lightning Bolt", 30)]), cards));
        Assert.True(DeckRules.Fits(banned, DeckFormat.Freeform, null));
        Assert.Equal(["No Such Card is not a card the engine plays."], DeckRules.Problems(Deck(DeckFormat.FreeformKey, [new("No Such Card", 1)]), cards));
    }
}
