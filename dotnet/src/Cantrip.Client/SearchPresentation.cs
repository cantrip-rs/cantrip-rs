using Cantrip.Protocol;

namespace Cantrip.Client;

/// <summary>
/// What a library search says (CR 701.23), transport and renderer independent: the zones it searches, as the host names
/// them (<see cref="SearchLibraryPromptMessage.Zones"/>: the library alone, or with it the graveyard and hand of the same
/// instruction, or those alone when the library can't be searched), the cards it looks for and where they go.
/// </summary>
/// <param name="Title">"Search your library", "Search Bot2's graveyard, hand and library".</param>
/// <param name="Detail">The cards it looks for and where they go, and how many are chosen.</param>
/// <param name="Empty">What the window says when it shows no card.</param>
/// <param name="Confirm">The button that sends the cards chosen, named for what it does with them.</param>
/// <param name="FindsNothing">
/// A search that can find no card - for up to zero (Settle the Wreckage with nothing exiled), or for as many as can be found
/// when none can: still a look through every card in the zones (CR 701.23a), which one button finishes.
/// </param>
public sealed record SearchPresentation(string Title, string Detail, string Empty, string Confirm, bool FindsNothing)
{
    /// <summary>The web client's wording of the search, <paramref name="picked"/> cards chosen so far.</summary>
    public static SearchPresentation Describe(GameClient client, SearchLibraryPromptMessage prompt, int picked)
    {
        ArgumentNullException.ThrowIfNull(client);
        ArgumentNullException.ThrowIfNull(prompt);

        // Whose zones: the searcher's own, or another player's (Deadly Cover-Up searches its owner's), named so the player
        // never reads "your library" of someone else's.
        string owner = prompt.Owner == 0 || prompt.Owner == client.Seat
            ? "your"
            : $"{client.View?.Players.FirstOrDefault(player => player.Seat == prompt.Owner)?.Name ?? $"seat {prompt.Owner}"}'s";
        string library = $"{owner} library";
        string zones = Zones(owner, prompt.Zones);
        string destination = prompt.Destination switch
        {
            SearchDestinationView.TopOfLibrary => $"to put on top of {library}",
            SearchDestinationView.Graveyard => $"to put into {owner} graveyard",
            SearchDestinationView.Battlefield => "to put onto the battlefield",
            SearchDestinationView.BattlefieldTapped => "to put onto the battlefield tapped",
            SearchDestinationView.CastFree => "to cast without paying its mana cost",
            SearchDestinationView.Found => string.Empty,
            SearchDestinationView.LandTappedElseHand => $"a land card to put onto the battlefield tapped, any other into {owner} hand",
            SearchDestinationView.Exile => "to exile",
            SearchDestinationView.ExileFaceDown => "to exile face down",
            SearchDestinationView.Cast => "to cast as the effect resolves",
            _ => $"to put into {owner} hand",
        };
        string take = prompt.Destination switch
        {
            SearchDestinationView.Exile or SearchDestinationView.ExileFaceDown => "Exile",
            SearchDestinationView.Cast or SearchDestinationView.CastFree => "Cast",
            SearchDestinationView.Battlefield or SearchDestinationView.BattlefieldTapped => "Put onto the battlefield",
            _ => "Take",
        };

        // Where they go, said after the cards; a search that says only what it looks for (Transmute Artifact) says what follows,
        // and one whose card goes one of two ways by its type (Archdruid's Charm) says both.
        string what = prompt.Destination switch
        {
            SearchDestinationView.Found => "  ·  what becomes of it is decided once it is found",
            SearchDestinationView.LandTappedElseHand => $"  ·  {destination}",
            _ => $" {destination}",
        };

        // The cards it looks for, as its rule words them: "a basic land card", "up to 2 cards with different names".
        string noun = prompt.Kind.Length > 0 ? $"{prompt.Kind} card" : "card";
        string asks = string.Concat(prompt.Words.Select(words => " " + words));
        bool findsNothing = prompt.Count == 0 && !prompt.AnyNumber;
        string detail = findsNothing
            // Up to zero is no card, not a choice of none: the search is a look through the zones, and then it is done.
            ? $"It can find no {noun}s{asks}  ·  look through {zones}, then finish the search"
            : prompt.Count == 1
            ? $"Choose {("aeiou".Contains(noun[0], StringComparison.OrdinalIgnoreCase) ? "an" : "a")} {noun}{asks}{what}  ·  {picked} chosen"
            : prompt.AnyNumber
            ? $"Choose any number of {noun}s{asks}{what}  ·  {picked} chosen"
            : $"Choose {(prompt.Optional ? "up to " : string.Empty)}{prompt.Count} {noun}s{asks}{what}  ·  {picked} chosen";

        return new SearchPresentation(
            $"Search {zones}",
            detail,
            $"Nothing in {zones} can be taken.",
            findsNothing ? "Finish the search" : picked == 0 ? take : picked == 1 ? $"{take} 1 card" : $"{take} {picked} cards",
            findsNothing);
    }

    /// <summary>
    /// The zones a search searches, <paramref name="whose"/> they are ("your", "Bot2's"), in the order its cards are listed:
    /// "your library", "Bot2's graveyard, hand and library", "your library and outside the game".
    /// </summary>
    public static string Zones(string whose, IReadOnlyList<ZoneKindView> zones)
    {
        ArgumentNullException.ThrowIfNull(zones);
        List<string> owned = [.. zones.Where(zone => zone != ZoneKindView.Sideboard).Select(Name)];
        // The cards a player owns outside the game are no zone of theirs (CR 400.11), so the search is said as the card says
        // it: "search your library and/or outside the game" (Turtles Forever).
        bool outside = zones.Contains(ZoneKindView.Sideboard);
        return owned.Count == 0
            ? outside ? $"{whose} cards outside the game" : $"{whose} library"
            : $"{whose} {Join(owned)}{(outside ? " and outside the game" : string.Empty)}";
    }

    private static string Name(ZoneKindView zone) => zone switch
    {
        ZoneKindView.Library => "library",
        ZoneKindView.Hand => "hand",
        ZoneKindView.Graveyard => "graveyard",
        ZoneKindView.Exile => "exiled cards",
        ZoneKindView.Battlefield => "permanents",
        ZoneKindView.Command => "command zone",
        _ => zone.ToString().ToLowerInvariant(),
    };

    /// <summary>"a", "a and b", "a, b and c".</summary>
    private static string Join(IReadOnlyList<string> items) =>
        items.Count == 1 ? items[0] : $"{string.Join(", ", items.Take(items.Count - 1))} and {items[^1]}";
}
