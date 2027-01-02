using System.Globalization;
using System.Text.RegularExpressions;
using Cantrip.Protocol;

namespace Cantrip.Decks;

/// <summary>
/// Whether a deck is legal for its format, and why not: the deck construction rules (CR 100.2a, 100.4a), each card's
/// place in the format (banned, restricted, not legal), and for Commander (CR 903) the commanders - one, or two that may
/// be paired (partner, partner with, friends forever, choose a Background, Doctor's companion) - a hundred cards, one of
/// each but the basic lands, and every card within the commanders' color identity.
/// <para>
/// A deck's companion (CR 702.139), chosen as it is built, is a card of its sideboard in a column of its own - in Commander
/// the one card a deck may have outside its hundred. It must have companion, and the deck must fulfil its condition: the
/// player's choice to reveal it before each game (CR 103.2b), made at deck building, so a deck that doesn't is refused.
/// </para>
/// <para>
/// The server's check and the deck editor's are this one: the server refuses a deck these find anything wrong with before it
/// deals a game with it (`DeckValidation`), and the editor shows the same as the deck changes. Whether a deck fulfils its
/// companion's condition (CR 702.139a) is the rules engine's to judge: the server asks it and passes the answer in.
/// </para>
/// </summary>
public static partial class DeckRules
{
    /// <summary>Everything wrong with a deck for the format it names, in the order a player would fix it; empty for a legal deck.</summary>
    /// <param name="cards">The catalog by card name; a card it does not have is one the engine does not play.</param>
    /// <param name="companionFulfilled">Whether the deck fulfils its companion's condition, as the rules engine judged it; null unjudged.</param>
    public static IReadOnlyList<string> Problems(SavedDeck deck, IReadOnlyDictionary<string, CatalogCard> cards, bool? companionFulfilled = null)
    {
        ArgumentNullException.ThrowIfNull(deck);
        if (DeckFormat.Find(deck.Format) is not { } format)
        {
            return [$"\"{deck.Format}\" is not a format a deck is built for."];
        }

        return Problems(deck, format, cards, companionFulfilled);
    }

    /// <summary>Everything wrong with a deck for a format, in the order a player would fix it; empty for a legal deck.</summary>
    public static IReadOnlyList<string> Problems(SavedDeck deck, DeckFormat format, IReadOnlyDictionary<string, CatalogCard> cards, bool? companionFulfilled = null)
    {
        ArgumentNullException.ThrowIfNull(deck);
        ArgumentNullException.ThrowIfNull(format);
        ArgumentNullException.ThrowIfNull(cards);
        List<string> problems = [];
        string companion = deck.Companion?.Trim() ?? string.Empty;
        int main = deck.Main.Sum(entry => entry.Count);
        // A companion is a card of the sideboard (CR 400.11a), in its own column.
        int side = deck.Side.Sum(entry => entry.Count) + (companion.Length > 0 ? 1 : 0);
        int commanders = deck.Commanders.Sum(entry => entry.Count);

        if (format.IsFreeform)
        {
            // No deck-construction restriction (Freeform): nothing of size, sideboard, legality or copies.
        }
        else if (format.IsCommander)
        {
            problems.AddRange(CommanderProblems(deck, cards));
            if (main + commanders != format.MainSize)
            {
                problems.Add($"A Commander deck is exactly {format.MainSize} cards with its commander: this one is {main + commanders}.");
            }

            // A companion is not one of the hundred (CR 702.139d, the Commander rulings): the one card a deck may have outside them.
            if (deck.Side.Sum(entry => entry.Count) > 0)
            {
                problems.Add("A Commander deck has no sideboard, but for its companion.");
            }
        }
        else
        {
            if (commanders > 0)
            {
                problems.Add($"Only a Commander deck has a commander.");
            }

            if (main < format.MainSize)
            {
                problems.Add($"A {format.Title} deck is at least {format.MainSize} cards: this one is {main}.");
            }

            if (side > format.SideSize)
            {
                problems.Add($"A sideboard is at most {format.SideSize} cards, its companion included: this one is {side}.");
            }
        }

        // Each card by name, across the deck, the sideboard, the companion and the command zone.
        IEnumerable<DeckEntry> chosen = companion.Length > 0 ? [new DeckEntry(companion, 1)] : [];
        foreach (IGrouping<string, DeckEntry> named in deck.Commanders.Concat(deck.Main).Concat(deck.Side).Concat(chosen)
            .GroupBy(entry => entry.Card, StringComparer.Ordinal).OrderBy(group => group.Key, StringComparer.Ordinal))
        {
            int copies = named.Sum(entry => entry.Count);
            if (!cards.TryGetValue(named.Key, out CatalogCard? card))
            {
                problems.Add($"{named.Key} is not a card the engine plays.");
                continue;
            }

            // A Limited deck's cards are its pool's (CR 100.2b), and Freeform holds a deck to nothing: no format's legality.
            string legality = format.IsLimited || format.IsFreeform ? Legality.Legal : card.LegalityIn(format.Key);
            if (legality == Legality.Banned)
            {
                problems.Add($"{named.Key} is banned in {format.Title}.");
            }
            else if (!Legality.Allows(legality))
            {
                problems.Add($"{named.Key} is not legal in {format.Title}.");
            }

            int most = legality == Legality.Restricted ? 1 : MostCopies(card, format);
            if (copies > most)
            {
                problems.Add(legality == Legality.Restricted
                    ? $"{named.Key} is restricted in {format.Title}: one copy at most, not {copies}."
                    : $"{named.Key}: {copies} copies, more than the {most} a {format.Title} deck may have.");
            }
        }

        // The companion (CR 702.139a): a card with companion, whose condition the deck fulfils as the engine judges it.
        if (companion.Length > 0 && cards.TryGetValue(companion, out CatalogCard? chosenCard))
        {
            if (!HasCompanion(chosenCard))
            {
                problems.Add($"{companion} has no companion ability, so it can't be the deck's companion.");
            }
            else if (companionFulfilled == false)
            {
                problems.Add($"{companion} can't be the deck's companion: the deck doesn't fulfil its companion condition.");
            }
        }

        return problems;
    }

    /// <summary>
    /// How many copies of a card a deck may have: any number of a basic land (CR 100.2a), of a card that says a deck
    /// can have any number of it, as many as one that says how many (Seven Dwarves); otherwise the format's limit.
    /// </summary>
    public static int MostCopies(CatalogCard card, DeckFormat format)
    {
        ArgumentNullException.ThrowIfNull(card);
        ArgumentNullException.ThrowIfNull(format);
        if (card.Card.Supertypes.Contains(SupertypeView.Basic) || card.Card.OracleText.Contains("A deck can have any number of cards named", StringComparison.Ordinal))
        {
            return int.MaxValue;
        }

        Match upTo = UpTo().Match(card.Card.OracleText);
        if (upTo.Success && Number(upTo.Groups[1].Value) is { } number)
        {
            return number;
        }

        return format.Copies;
    }

    /// <summary>Whether a card can be a deck's commander on its own merits (CR 903.3).</summary>
    public static bool CanBeCommander(CatalogCard card)
    {
        ArgumentNullException.ThrowIfNull(card);
        ObjectView face = card.Card;
        bool legendary = face.Supertypes.Contains(SupertypeView.Legendary);
        bool creature = face.CardTypes.Contains(CardTypeView.Creature);
        bool box = (face.Power is not null && face.Toughness is not null)
            || (face.PrintedPower.HasValue && face.PrintedToughness.HasValue);
        bool vehicleOrSpacecraftBox = (face.Subtypes.Contains("Vehicle", StringComparer.Ordinal) || face.Subtypes.Contains("Spacecraft", StringComparer.Ordinal)) && box;
        bool spacecraftStation = face.Subtypes.Contains("Spacecraft", StringComparer.Ordinal) && !string.IsNullOrEmpty(face.StationPt);
        return (legendary && (creature || vehicleOrSpacecraftBox || spacecraftStation))
            || face.OracleText.Contains("can be your commander", StringComparison.Ordinal);
    }

    /// <summary>Whether a card is a Background (CR 702.124k): a legendary enchantment, the second commander of one that chooses a Background.</summary>
    public static bool IsBackground(CatalogCard card)
    {
        ArgumentNullException.ThrowIfNull(card);
        ObjectView face = card.Card;
        return face.Supertypes.Contains(SupertypeView.Legendary) && face.CardTypes.Contains(CardTypeView.Enchantment)
            && face.Subtypes.Contains("Background", StringComparer.Ordinal);
    }

    /// <summary>
    /// Whether a card can go in the command zone of a deck whose commanders are already <paramref name="others"/>: alone,
    /// one that can be a commander; beside another, one the pairing rules let the two be together.
    /// </summary>
    public static bool CanJoinCommanders(CatalogCard card, IReadOnlyList<CatalogCard> others)
    {
        ArgumentNullException.ThrowIfNull(card);
        ArgumentNullException.ThrowIfNull(others);
        return others.Count switch
        {
            0 => CanBeCommander(card) || IsBackground(card),
            1 => CanPair(others[0], card),
            _ => false,
        };
    }

    /// <summary>
    /// Whether two cards can be a deck's commanders together (CR 702.124): both with partner, each partnered with the
    /// other by name, both with the same partner kind (Partner - Survivors) or friends forever, one that chooses a
    /// Background with a Background, or a Doctor's companion with a legendary Time Lord Doctor.
    /// </summary>
    public static bool CanPair(CatalogCard a, CatalogCard b)
    {
        ArgumentNullException.ThrowIfNull(a);
        ArgumentNullException.ThrowIfNull(b);
        if (string.Equals(a.Name, b.Name, StringComparison.Ordinal))
        {
            return false;
        }

        Pairing first = PairingOf(a), second = PairingOf(b);
        if (first.ChoosesBackground && IsBackground(b) && CanBeCommander(a)) return true;
        if (second.ChoosesBackground && IsBackground(a) && CanBeCommander(b)) return true;
        if (!CanBeCommander(a) || !CanBeCommander(b)) return false;
        if (first.Partner && second.Partner) return true;
        if (first.PartnerWith == b.Name && second.PartnerWith == a.Name) return true;
        if (first.Kind is { } kind && kind == second.Kind) return true;
        if (first.FriendsForever && second.FriendsForever) return true;
        if (first.Companion && IsDoctor(b)) return true;
        return second.Companion && IsDoctor(a);
    }

    /// <summary>
    /// Whether a card has companion (CR 702.139a): a line of its rules text is "Companion — [condition]". Not a Doctor's
    /// companion, which is a partner ability (CR 702.124m) and says nothing of a sideboard.
    /// </summary>
    public static bool HasCompanion(CatalogCard card)
    {
        ArgumentNullException.ThrowIfNull(card);
        return HasCompanion(card.Card);
    }

    /// <inheritdoc cref="HasCompanion(CatalogCard)"/>
    public static bool HasCompanion(ObjectView card)
    {
        ArgumentNullException.ThrowIfNull(card);
        return card.OracleText.Split('\n').Any(line => CompanionLine().IsMatch(line.Trim()));
    }

    /// <summary>
    /// The starting deck a companion's condition is judged by, each card once per copy (CR 702.139b): the deck without its
    /// sideboard, and in Commander with its commanders, which are part of it until the game sets them aside (CR 103.2c).
    /// </summary>
    public static IReadOnlyList<string> StartingDeck(SavedDeck deck)
    {
        ArgumentNullException.ThrowIfNull(deck);
        return [.. deck.Commanders.Concat(deck.Main).SelectMany(entry => Enumerable.Repeat(entry.Card, Math.Max(0, entry.Count)))];
    }

    /// <summary>The colors a deck's cards are held to: every color in its commanders' identities (CR 903.4).</summary>
    public static HashSet<ColorView> IdentityOf(IEnumerable<CatalogCard> commanders)
    {
        ArgumentNullException.ThrowIfNull(commanders);
        return [.. commanders.SelectMany(commander => commander.Identity)];
    }

    /// <summary>Whether a card's color is chosen before the game begins if it is a commander, the choice applying as the deck is built (CR 903.4b).</summary>
    public static bool ChoosesCommanderColor(CatalogCard card)
    {
        ArgumentNullException.ThrowIfNull(card);
        return card.Card.OracleText.Contains("is your commander, choose a color before the game begins.", StringComparison.Ordinal);
    }

    /// <summary>
    /// The color identities a deck may be held to. It is one, its commanders' (<see cref="IdentityOf"/>), unless a commander's color
    /// is chosen (<see cref="ChoosesCommanderColor"/>): then it is that with a color more, any with which the most of the deck's cards
    /// are within it or let in by a commander's own text (<see cref="LetsIn"/>). A deck is legal if one of them has every card of it.
    /// </summary>
    public static IReadOnlyList<HashSet<ColorView>> IdentitiesOf(IEnumerable<CatalogCard> commanders, IEnumerable<CatalogCard> deck)
    {
        ArgumentNullException.ThrowIfNull(commanders);
        ArgumentNullException.ThrowIfNull(deck);
        List<CatalogCard> named = [.. commanders];
        HashSet<ColorView> printed = IdentityOf(named);
        if (!named.Any(ChoosesCommanderColor))
        {
            return [printed];
        }

        List<CatalogCard> cards = [.. deck];
        List<(HashSet<ColorView> Identity, int Within)> choices = [.. Enum.GetValues<ColorView>()
            .Select(color => new HashSet<ColorView>(printed) { color })
            .Select(identity => (identity, cards.Count(card => Within(card, identity) || named.Any(commander => LetsIn(commander, card)))))];
        int most = choices.Max(choice => choice.Within);
        return [.. choices.Where(choice => choice.Within == most).Select(choice => choice.Identity)];
    }

    /// <summary>Whether a card fits a color identity: each of its own colors is among them (CR 903.5c).</summary>
    public static bool Within(CatalogCard card, IReadOnlySet<ColorView> identity)
    {
        ArgumentNullException.ThrowIfNull(card);
        ArgumentNullException.ThrowIfNull(identity);
        return card.Identity.All(identity.Contains);
    }

    /// <summary>
    /// Whether a commander's own text lets a card into its deck whatever the card's color identity (it changes CR 903.5c):
    /// "A deck with this commander can have creature cards with mana value 7 or greater of any color identity and any basic
    /// land cards" (Maular), "... can have Aura cards of any color identity and any basic land cards" (The Unluckiest
    /// Planeswalker).
    /// </summary>
    public static bool LetsIn(CatalogCard commander, CatalogCard card)
    {
        ArgumentNullException.ThrowIfNull(commander);
        ArgumentNullException.ThrowIfNull(card);
        Match allowed = OfAnyIdentity().Match(commander.Card.OracleText);
        if (!allowed.Success)
        {
            return false;
        }

        if (card.Card.Supertypes.Contains(SupertypeView.Basic) && card.Card.CardTypes.Contains(CardTypeView.Land))
        {
            return true;
        }

        if (allowed.Groups[1].Value == "Aura")
        {
            return card.Card.Subtypes.Contains("Aura", StringComparer.Ordinal);
        }

        return card.Card.CardTypes.Contains(CardTypeView.Creature)
            && (!allowed.Groups[2].Success || card.Card.ManaValue >= int.Parse(allowed.Groups[2].Value, CultureInfo.InvariantCulture));
    }

    /// <summary>Whether a card may be put in a deck of a format, by its legality there and, for Commander with its commanders chosen, by their identity.</summary>
    public static bool Fits(CatalogCard card, DeckFormat format, IReadOnlySet<ColorView>? identity, IReadOnlyList<CatalogCard>? commanders = null)
    {
        ArgumentNullException.ThrowIfNull(card);
        ArgumentNullException.ThrowIfNull(format);
        // Freeform and Limited hold no card to a format's legality.
        return (format.IsFreeform || format.IsLimited || Legality.Allows(card.LegalityIn(format.Key)))
            && (!format.IsCommander || identity is null || Within(card, identity) || commanders?.Any(commander => LetsIn(commander, card)) == true);
    }

    private static IEnumerable<string> CommanderProblems(SavedDeck deck, IReadOnlyDictionary<string, CatalogCard> cards)
    {
        List<CatalogCard> commanders = [.. deck.Commanders.SelectMany(entry => Enumerable.Repeat(entry.Card, entry.Count))
            .Select(name => cards.GetValueOrDefault(name)).OfType<CatalogCard>()];
        int named = deck.Commanders.Sum(entry => entry.Count);
        if (named == 0)
        {
            yield return "A Commander deck needs a commander.";
            yield break;
        }

        if (named > 2)
        {
            yield return $"A deck has one commander, or two that may be paired: this one has {named}.";
            yield break;
        }

        if (commanders.Count != named)
        {
            // A card the engine does not play is said once, with the rest of the deck's cards.
            yield break;
        }

        if (commanders.Count == 1 && !CanBeCommander(commanders[0]))
        {
            yield return IsBackground(commanders[0])
                ? $"{commanders[0].Name} is a Background: it is a commander only beside one that says \"Choose a Background\"."
                : $"{commanders[0].Name} can't be a commander: it is not a legendary creature or a legendary Vehicle or Spacecraft with a power and toughness box.";
        }
        else if (commanders.Count == 2 && !CanPair(commanders[0], commanders[1]))
        {
            yield return $"{commanders[0].Name} and {commanders[1].Name} can't be commanders together: neither pairs with the other (partner, partner with, friends forever, choose a Background, Doctor's companion).";
        }

        HashSet<ColorView> identity = IdentitiesOf(commanders, deck.Main.Concat(deck.Side).Select(entry => entry.Card).Append(deck.Companion)
            .Distinct(StringComparer.Ordinal).Select(name => cards.GetValueOrDefault(name)).OfType<CatalogCard>())[0];
        foreach (string outside in deck.Main.Concat(deck.Side).Select(entry => entry.Card).Distinct(StringComparer.Ordinal)
            .Where(name => cards.TryGetValue(name, out CatalogCard? card) && !Within(card, identity) && !commanders.Any(commander => LetsIn(commander, card))).Order(StringComparer.Ordinal))
        {
            yield return $"{outside} is outside the commander's color identity.";
        }

        // The companion is held to it as the deck is (the Commander rules for companions; CR 903.4).
        if (deck.Companion is { Length: > 0 } companion && cards.TryGetValue(companion, out CatalogCard? chosen) && !Within(chosen, identity))
        {
            yield return $"The companion {companion} is outside the commander's color identity.";
        }
    }

    /// <summary>What a card's keyword lines say about who it can be a commander with.</summary>
    private sealed record Pairing(bool Partner, string? PartnerWith, string? Kind, bool FriendsForever, bool ChoosesBackground, bool Companion);

    private static Pairing PairingOf(CatalogCard card)
    {
        bool partner = false, friends = false, background = false, companion = false;
        string? with = null, kind = null;
        foreach (string raw in card.Card.OracleText.Split('\n'))
        {
            string line = Reminder().Replace(raw, string.Empty).Trim();
            if (line.StartsWith("Partner with ", StringComparison.Ordinal))
            {
                with = line["Partner with ".Length..].Trim();
                continue;
            }

            Match kinded = PartnerKind().Match(line);
            if (kinded.Success)
            {
                kind = kinded.Groups[1].Value.Trim();
                continue;
            }

            foreach (string keyword in line.Split(',', StringSplitOptions.TrimEntries | StringSplitOptions.RemoveEmptyEntries))
            {
                switch (keyword.ToLowerInvariant())
                {
                    case "partner": partner = true; break;
                    case "friends forever": friends = true; break;
                    case "choose a background": background = true; break;
                    case "doctor's companion": companion = true; break;
                }
            }
        }

        return new Pairing(partner, with, kind, friends, background, companion);
    }

    /// <summary>A legendary Time Lord Doctor creature with no other creature types: who a Doctor's companion may be beside (CR 702.124m).</summary>
    private static bool IsDoctor(CatalogCard card) =>
        card.Card.Supertypes.Contains(SupertypeView.Legendary) && card.Card.CardTypes.Contains(CardTypeView.Creature)
        && card.Card.Subtypes.Count == 2 && card.Card.Subtypes.Contains("Time Lord", StringComparer.Ordinal) && card.Card.Subtypes.Contains("Doctor", StringComparer.Ordinal);

    private static int? Number(string word) => int.TryParse(word, out int digits) ? digits : word.ToLowerInvariant() switch
    {
        "one" => 1, "two" => 2, "three" => 3, "four" => 4, "five" => 5, "six" => 6, "seven" => 7, "eight" => 8, "nine" => 9, "ten" => 10,
        _ => null,
    };

    [GeneratedRegex(@"A deck can have up to (\w+) cards named", RegexOptions.CultureInvariant)]
    private static partial Regex UpTo();

    [GeneratedRegex(@"\([^)]*\)", RegexOptions.CultureInvariant)]
    private static partial Regex Reminder();

    [GeneratedRegex(@"^Partner\s*[—-]\s*(.+)$", RegexOptions.CultureInvariant)]
    private static partial Regex PartnerKind();

    [GeneratedRegex(@"A deck with this commander can have (Aura|creature) cards (?:with mana value (\d+) or greater )?of any color identity and any basic land cards", RegexOptions.CultureInvariant)]
    private static partial Regex OfAnyIdentity();

    [GeneratedRegex(@"^Companion\s*[—-]", RegexOptions.CultureInvariant)]
    private static partial Regex CompanionLine();
}
