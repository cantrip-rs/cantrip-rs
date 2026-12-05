using Cantrip.Protocol;
using Xunit;
using static Cantrip.Client.Tests.TacticsBoard;

namespace Cantrip.Client.Tests;

/// <summary>
/// What the choice window says of a library search (CR 701.23): it names the zones the host says were searched - the library,
/// or with it the graveyard and hand the same instruction searches, or those alone when the library can't be searched -
/// never the library alone for a search of three zones, and a search that can find nothing is worded as the look it is.
/// </summary>
public sealed class SearchCaptionTests
{
    [Fact]
    public void A_search_of_the_library_alone_is_titled_by_the_library()
    {
        ObjectView swamp = Card(10, "Swamp", ZoneKindView.Library, Me);
        SearchPresentation shown = SearchPresentation.Describe(Seated([swamp]), Search(Me, 1, CountKindView.UpTo, [swamp]), 0);

        Assert.Equal("Search your library", shown.Title);
        Assert.Equal("Choose a card to put into your hand  ·  0 chosen", shown.Detail);
        Assert.Equal("Nothing in your library can be taken.", shown.Empty);
        Assert.Equal("Take", shown.Confirm);
        Assert.False(shown.FindsNothing);
    }

    [Fact]
    public void A_search_of_an_opponents_graveyard_hand_and_library_names_all_three()
    {
        // Deadly Cover-Up, The Stone Brain, Necromentia: one search of the three zones, the graveyard's and hand's cards first.
        ObjectView buried = Card(10, "Ornithopter", ZoneKindView.Graveyard, Them);
        ObjectView held = Card(11, "Island", ZoneKindView.Hand, Them);
        ObjectView stacked = Card(12, "Ornithopter", ZoneKindView.Library, Them);
        SearchLibraryPromptMessage prompt = Search(Them, 2, CountKindView.AnyNumber, [buried, held, stacked], SearchDestinationView.Exile);
        prompt.Zones = [ZoneKindView.Graveyard, ZoneKindView.Hand, ZoneKindView.Library];

        SearchPresentation shown = SearchPresentation.Describe(Seated([buried, held, stacked]), prompt, 1);

        Assert.Equal("Search Bot 2's graveyard, hand and library", shown.Title);
        Assert.Equal("Choose any number of cards to exile  ·  1 chosen", shown.Detail);
        Assert.Equal("Nothing in Bot 2's graveyard, hand and library can be taken.", shown.Empty);
        Assert.Equal("Exile 1 card", shown.Confirm);
    }

    [Fact]
    public void A_zone_searched_is_named_though_it_holds_no_card_and_a_library_not_searched_is_not()
    {
        // Agency Outfitter with an empty library: the library is still searched. Under Ashiok, Dream Render the library can't
        // be, and only the graveyard and hand are.
        ObjectView buried = Card(10, "Magnifying Glass", ZoneKindView.Graveyard, Me);
        SearchLibraryPromptMessage prompt = Search(Me, 2, CountKindView.UpTo, [buried], SearchDestinationView.Battlefield);
        prompt.Zones = [ZoneKindView.Graveyard, ZoneKindView.Hand, ZoneKindView.Library];
        GameClient client = Seated([buried]);

        Assert.Equal("Search your graveyard, hand and library", SearchPresentation.Describe(client, prompt, 0).Title);

        prompt.Zones = [ZoneKindView.Graveyard, ZoneKindView.Hand];
        SearchPresentation forbidden = SearchPresentation.Describe(client, prompt, 0);
        Assert.Equal("Search your graveyard and hand", forbidden.Title);
        Assert.DoesNotContain("library", forbidden.Detail, StringComparison.Ordinal);
    }

    [Fact]
    public void A_search_outside_the_game_says_so_as_the_card_does()
    {
        // Turtles Forever: "Search your library and/or outside the game".
        ObjectView outside = Card(10, "Leonardo", ZoneKindView.Sideboard, Me);
        SearchLibraryPromptMessage prompt = Search(Me, 4, CountKindView.UpTo, [outside]);
        prompt.Zones = [ZoneKindView.Sideboard, ZoneKindView.Library];
        GameClient client = Seated([outside]);

        Assert.Equal("Search your library and outside the game", SearchPresentation.Describe(client, prompt, 0).Title);

        prompt.Zones = [ZoneKindView.Sideboard];
        Assert.Equal("Search your cards outside the game", SearchPresentation.Describe(client, prompt, 0).Title);
    }

    [Fact]
    public void A_search_for_zero_cards_is_a_look_through_the_library_that_one_button_finishes()
    {
        // Settle the Wreckage with nothing exiled: "search your library for up to that many basic land cards" with that many 0.
        ObjectView plains = Card(10, "Plains", ZoneKindView.Library, Me, CardTypeView.Land);
        SearchLibraryPromptMessage prompt = Search(Me, 0, CountKindView.UpTo, [plains], SearchDestinationView.BattlefieldTapped);
        prompt.Kind = "basic land";
        prompt.Verdict = new() { Complete = true };

        SearchPresentation shown = SearchPresentation.Describe(Seated([plains]), prompt, 0);

        Assert.True(shown.FindsNothing);
        Assert.Equal("Search your library", shown.Title);
        Assert.Equal("It can find no basic land cards  ·  look through your library, then finish the search", shown.Detail);
        Assert.DoesNotContain("up to 0", shown.Detail, StringComparison.Ordinal);
        Assert.Equal("Finish the search", shown.Confirm);
    }

    [Fact]
    public void Any_number_with_nothing_to_find_is_still_any_number()
    {
        ObjectView island = Card(10, "Island", ZoneKindView.Library, Them);
        SearchLibraryPromptMessage prompt = Search(Them, 0, CountKindView.AnyNumber, [island], SearchDestinationView.Exile);
        prompt.Verdict = new() { Complete = true };

        SearchPresentation shown = SearchPresentation.Describe(Seated([island]), prompt, 0);

        Assert.False(shown.FindsNothing);
        Assert.StartsWith("Choose any number of cards to exile", shown.Detail, StringComparison.Ordinal);
    }

    private static ObjectView Card(int handle, string name, ZoneKindView zone, int owner, CardTypeView type = CardTypeView.Artifact) => new()
    {
        Handle = Handle(handle),
        Zone = zone,
        ZoneOwner = owner,
        Kind = ObjectKindView.Card,
        Owner = owner,
        Controller = owner,
        Name = name,
        CardTypes = [type],
    };

    private static SearchLibraryPromptMessage Search(
        int owner, int count, CountKindView countKind, IReadOnlyList<ObjectView> cards, SearchDestinationView destination = SearchDestinationView.Hand) => new()
    {
        Player = Me,
        Owner = owner,
        Count = count,
        CountKind = countKind,
        Library = [.. cards.Select(card => card.Handle)],
        Verdict = new() { Addable = [.. cards.Select(card => card.Handle)], Complete = countKind != CountKindView.Exactly },
        Destination = destination,
    };
}
