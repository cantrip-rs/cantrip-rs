//! Library recipes (CR 401, 701.23): searching, looking at the top, exiling it to play.
//!
//! **A search is `search`, or one of the `find_to_*` wrappers, with a rule from `crate::select`** ("a basic land card",
//! "up to two land cards", "cards with different names"). `Find` and the `search_to_*` wrappers, which take a count and a
//! closure, are kept for existing cards; new cards use the rules.

use crate::{search_library, top_of_library};
use cantrip_api::*;

/// The cards of `owner`'s library as a search shows them: bottom first, as the C# engine lists them.
pub fn searched_cards(q: &dyn Query, owner: PlayerId) -> Vec<ObjectId> {
    let mut library: Vec<ObjectId> = q.state().zone(Zone::library(owner)).to_vec();
    library.reverse();
    library
}

/// The cards of `owner`'s library `searcher` looks at when they search it, bottom first as `searched_cards` lists them: all of them, or
/// only the top ones where an effect replaces the search with that (`search_portion`, CR 701.23f), as Aven Mindcensor does. The
/// search is a search of the library all the same: it is recorded, and the shuffle is of the whole library.
pub fn searched_portion(q: &dyn Query, searcher: PlayerId, owner: PlayerId) -> Vec<ObjectId> {
    let library = searched_cards(q, owner);
    let kept = search_portion(q, searcher, owner).map_or(library.len(), |count| library.len().min(count as usize));
    library[library.len() - kept..].to_vec()
}

/// "The top card of each player's library" (CR 401.2, 101.4): of each player still in the game, the active player first, none for an
/// empty library. Etali, Primal Storm, Tibalt, Cosmic Impostor and Mezzio Mugger exile them together.
pub fn top_card_of_each_library(q: &dyn Query) -> Vec<ObjectId> {
    q.state().apnap().filter_map(|p| q.state().zone(Zone::library(p)).first().copied()).collect()
}

/// "Exile the top card of your library" (CR 401.2, 406.3) for an ability whose object's other text is about the "cards exiled with this
/// [permanent]" (CR 607.2a): exiled face up and recorded as exiled with it, so `Query::exiled_with` finds it. Nothing for an empty
/// library. Theater of Horrors and Pick Up the Pace print it.
pub fn exile_your_top_card_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 1);
    g.exile_with(&top, g.linked(item), false);
    Ok(())
}

/// `searcher` searches the library of `owner` (CR 701.23, 701.23f; the same player for "search your library") for the
/// cards `rule` allows (`crate::select`: `select::CARD`, `select::basic_land_cards(up_to(2))`), and they come back in the
/// order chosen. The whole library is shown (or its top cards, where an effect has the player search those instead:
/// `searched_portion`, CR 701.23f), and the searcher is told the cards found go to `destination`. Asked whenever
/// the library has cards, even when the rule can take none of them: to search a zone is to look at all the cards in it
/// (CR 701.23a), so a search for zero cards, as Settle the Wreckage can make, still shows the library. The search is
/// recorded either way (`Game::searching`: a further search of the library that the same effect makes before it is shuffled
/// is part of the first, and the engine records it once, CR 701.23h). A search the spell or ability can't cause (`Game::may_search`, CR 101.2) is not made: nothing is
/// asked or found and no search is recorded, and the caller's "then shuffle" still shuffles (Ashiok, Dream Render's
/// ruling). What becomes of the cards, and the shuffle, are the caller's.
pub fn search(g: &mut dyn Game, searcher: PlayerId, owner: PlayerId, source: ObjectId, destination: SearchDestination, rule: Selection) -> Result<Vec<ObjectId>, Suspend> {
    search_with(g, searcher, owner, source, destination, rule, &[])
}

/// "Search your library for [rule], exile them, then shuffle" (CR 701.23a, 701.13a, 701.24a): the cards found are exiled together,
/// and the library is shuffled even when none is found. Mana Severance (any number of land cards), Manipulate Fate (three cards) and
/// Selective Memory (any number of nonland cards) print it.
pub fn search_exile_and_shuffle(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    let you = item.controller;
    let found = search(g, you, you, item.object, SearchDestination::Exile, rule)?;
    g.exile_all(&found);
    g.shuffle(you);
    Ok(())
}

/// `search`, the cards of the zones `also` (`owner`'s, CR 701.23a: one instruction searches one player's zones) shown with
/// the library's and chosen from with them: a search of other zones in the same instruction, such as the searcher's own
/// hand (`search_zone_and_or_library`) or another player's graveyard and hand
/// (`exile_named_from_graveyard_hand_and_library`). Those zones are searched even when the library search can't be made
/// (`Game::may_search`), the library then left out - of the cards shown, of the cards `rule` lists as eligible and of the
/// zones the searcher is told are searched alike, so no card of the library is named anywhere in the question (its objects
/// are shown to the searcher).
///
/// The cards found that an effect has the searcher exile instead (Opposition Agent) are not among those given back (`Game::searching`).
pub fn search_with(g: &mut dyn Game, searcher: PlayerId, owner: PlayerId, source: ObjectId, destination: SearchDestination, rule: Selection, also: &[Zone]) -> Result<Vec<ObjectId>, Suspend> {
    let search = LibrarySearch { searcher, library: owner };
    let found = g.searching(&[search], &mut |g| Ok(vec![find_among(g, search, source, destination, rule.clone(), also)?]))?;
    Ok(found.into_iter().next().unwrap_or_default())
}

/// What the searcher finds of the cards of the library and the zones `also`, in a search under way (`Game::searching`): the question of
/// `search_with`.
fn find_among(g: &mut dyn Game, LibrarySearch { searcher, library: owner }: LibrarySearch, source: ObjectId, destination: SearchDestination, mut rule: Selection, also: &[Zone]) -> Result<Vec<ObjectId>, Suspend> {
    let may_search = g.may_search(searcher, owner);
    let also_zones = also.iter().fold(ZoneKinds::NONE, |kinds, zone| kinds.with(zone.kind()));
    let zones = if may_search { also_zones.with(ZoneKind::Library) } else { also_zones };
    // Cards are searched for, so a token that died earlier in this resolution is not among them (CR 108.2b, 111.7).
    let also: Vec<ObjectId> = also.iter().flat_map(|&zone| g.state().zone(zone).iter().copied()).filter(|&c| g.obj(c).is_card()).collect();
    let library: Vec<ObjectId> = if may_search { also.into_iter().chain(searched_portion(g, searcher, owner)).collect() } else { also };
    // Only a card searched can be found: none of a library that can't be searched, nor one below the cards searched instead of it.
    if let Some(among) = rule.among.as_mut() {
        among.retain(|card| library.contains(card));
    }
    // Every card searched is looked at (CR 701.23a), even when the rule can take none of them.
    if library.is_empty() {
        return Ok(Vec::new());
    }
    match g.ask(searcher, RequestKind::SearchLibrary { source, library, rule: Box::new(rule), destination, zones })? {
        Answer::Cards(cards) => Ok(cards),
        _ => Ok(Vec::new()),
    }
}

/// "Each [of `players`] may search their library for [the cards `rule` allows them]" (CR 101.4, 701.23): each in the order given (turn
/// order from the active player) is asked `ask` and, if they do, searches, before the next decides whether to, knowing what those
/// before did (CR 101.4b) - a search of its own for each, unlike `search_together`'s. So the rulings have it: "The player whose turn it is
/// searches their library (or chooses not to), then each other player in turn order does the same" (Veteran Explorer and Noble
/// Benefactor, 2008-04-01), "Each opponent will know what players before them did when deciding what they are going to do" (Rootweaver
/// Druid, 2020-11-10). Those who searched, in that order, with what each found; what becomes of the cards, together, and then the
/// shuffles are the caller's. A player whose search the effect can't cause isn't asked and doesn't search (`ask_may_search`).
/// Veteran Explorer, Noble Benefactor and Borderland Explorer print it.
pub fn each_may_search(g: &mut dyn Game, players: &[PlayerId], source: ObjectId, ask: &'static Question, destination: SearchDestination, rule: &dyn Fn(PlayerId) -> Selection) -> Result<Vec<(PlayerId, Vec<ObjectId>)>, Suspend> {
    let mut searched: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    crate::players::each_in_turn(g, players, |g, player| {
        if ask_may_search(g, player, source, ask)? {
            searched.push((player, search(g, player, player, source, destination, rule(player))?));
        }
        Ok(())
    })?;
    Ok(searched)
}

/// Each of `players` searches their own library at once (CR 701.23i): what each found of the cards `rule` allows them, in the order
/// given - turn order from the active player, in which they decide which cards to find, each knowing how many those before found and
/// not which (CR 101.4a-b). What becomes of the cards, together, and the shuffles are the caller's. A player who leaves the game
/// before their turn to choose has looked at their library with the others, and so searched it (CR 800.4i), and found nothing. Field
/// of Ruin, Scheming Symmetry and Tempt with Discovery print it.
pub fn search_together(g: &mut dyn Game, players: &[PlayerId], source: ObjectId, destination: SearchDestination, rule: &dyn Fn(PlayerId) -> Selection) -> Result<Vec<(PlayerId, Vec<ObjectId>)>, Suspend> {
    let searches: Vec<LibrarySearch> = players.iter().map(|&player| LibrarySearch::own(player)).collect();
    let found = g.searching(&searches, &mut |g| {
        look_together(g, players);
        let mut found = vec![Vec::new(); searches.len()];
        crate::players::each_in_turn(g, players, |g, player| {
            for (at, search) in searches.iter().enumerate().filter(|(_, s)| s.searcher == player) {
                found[at] = find_among(g, *search, source, destination, rule(player), &[])?;
            }
            Ok(())
        })?;
        Ok(found)
    })?;
    Ok(players.iter().copied().zip(found).collect())
}

/// "Each of those players looks at the appropriate cards at the same time" (CR 701.23i), in searches of `players` under way: a player
/// deciding for several of them - Opposition Agent's controller - has seen every one's library, which they see as they do (CR
/// 724.4), before deciding for the first. Each is shown again to who decides as that player is asked, so for a player nobody
/// decides two searches for there is nothing to look at ahead of it.
fn look_together(g: &mut dyn Game, players: &[PlayerId]) {
    for (at, &player) in players.iter().enumerate() {
        let decides = g.state().player_controller(player);
        if players[..at].iter().any(|&before| g.state().player_controller(before) == decides) && g.may_search(player, player) {
            let library = searched_portion(g, player, player);
            g.look_at(player, &library);
        }
    }
}

/// "Search target player's library for three cards and exile them. Then that player shuffles" (CR 701.23a, 701.13a, 701.24a): the
/// controller finds three cards of any kind, or all there are when the library has fewer (CR 701.23d), and they are exiled face up
/// together; nothing if the player is no longer a legal target (CR 608.2b). Jester's Cap and Earwig Squad (an opponent's) print it.
pub fn exile_three_cards_from_target_players_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_cards_from_target_players_library(g, item, 3)
}

/// "Search target player's library for `n` cards and exile them. Then that player shuffles" (CR 701.23a, 701.13a, 701.24a), whatever the
/// number: cards of any kind, all there are when the library has fewer (CR 701.23d), exiled face up together. The library is searched and
/// shuffled even for zero cards. Bitter Ordeal (one), Neverending Torment (the cards in your hand) and
/// `exile_three_cards_from_target_players_library` print it.
pub fn exile_cards_from_target_players_library(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    let Some(owner) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let found = search(g, item.controller, owner, item.object, SearchDestination::Exile, crate::select::cards(crate::select::as_many_as_can(n)))?;
    g.exile_all(&found);
    g.shuffle(owner);
    Ok(())
}

/// "Search target opponent's library for [a card `rule` allows] and put that card onto the battlefield under your control. Then that player
/// shuffles" (CR 701.23a, 701.23b, 110.2a, 701.24a): you search, may leave the card unfound where `rule` lets you, and the library is
/// shuffled either way; nothing if the player is no longer a legal target (CR 608.2b). Eternal Dominion and Inevitable Betrayal
/// print it.
pub fn take_from_target_players_library_onto_battlefield(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    let Some(owner) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let found = search(g, you, owner, item.object, SearchDestination::Battlefield, rule)?;
    g.put_all_onto_battlefield(&found.into_iter().map(|card| (card, you)).collect::<Vec<_>>())?;
    g.end_sentence();
    g.shuffle(owner);
    Ok(())
}

/// "Search target player's library for [cards `rule` allows] and put them into that player's graveyard. Then the player shuffles" (CR
/// 701.23a, 701.23b, 701.24a, 400.3): you search, the cards found go to the graveyard together, and the library is shuffled even if
/// none is found; nothing if the player is no longer a legal target (CR 608.2b). Quiet Speculation prints it.
pub fn put_from_target_players_library_into_graveyard(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    let Some(owner) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let found = search(g, item.controller, owner, item.object, SearchDestination::Graveyard, rule)?;
    into_graveyard(g, owner, &found);
    Ok(())
}

/// `player` searches their own library for the cards `rule` allows, revealing them with `reveal` ("reveal it").
fn find_by(g: &mut dyn Game, player: PlayerId, source: ObjectId, destination: SearchDestination, rule: Selection, reveal: bool) -> Result<Vec<ObjectId>, Suspend> {
    let found = search(g, player, player, source, destination, rule)?;
    if reveal {
        g.reveal(player, &found);
    }
    Ok(found)
}

/// "Search your library for [`rule`], [reveal it,] put it into your hand, then shuffle" (CR 701.23): the cards found, as
/// they are in the hand. Demonic Tutor (`select::CARD`) and the basic land searches (`select::BASIC_LAND_CARD`, revealed)
/// print it.
pub fn find_to_hand(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection, reveal: bool) -> Result<Vec<ObjectId>, Suspend> {
    let found = find_by(g, player, source, SearchDestination::Hand, rule, reveal)?;
    Ok(into_hand(g, player, &found, reveal))
}

/// "Search your library for a card, put that card into your hand, then shuffle" (CR 701.23): the spell or ability effect
/// itself. Demonic Tutor, Dark Petition, Splinters Technique and Hour of Victory print it.
pub fn search_for_a_card_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, crate::select::CARD, false)?;
    Ok(())
}

/// "Search your library for a card, put that card into your hand, then shuffle. You lose N life." (CR 701.23, 119.3): the life is
/// lost after the search, as the second sentence, whatever was found. Grim Tutor and The Cruelty of Gix print it of 3.
pub fn search_for_a_card_to_hand_then_lose_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_for_a_card_to_hand(g, item)?;
    g.lose_life(item.controller, N);
    Ok(())
}

/// "Search your library for an instant card or a card with flash, reveal it, put it into your hand, then shuffle" (CR 701.23): the
/// spell effect itself, the search free to find nothing (CR 701.23b). Mystical Teachings and Waterlogged Teachings print it.
pub fn search_for_an_instant_or_flash_card_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_hand(g, item.controller, item.object, crate::select::INSTANT_OR_FLASH_CARD, true)?;
    Ok(())
}

/// "Search your library for a Dragon card, reveal it, put it into your hand, then shuffle." (CR 701.23): a card with the subtype Dragon,
/// which the search may fail to find (CR 701.23b). "Dragon" is read through the source's words, as it last was if it has left (CR 612,
/// 113.7a). Maelstrom of the Spirit Dragon and Sivitri, Dragon Master print it.
pub fn search_for_a_dragon_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    search_to_hand(g, item.controller, item.object, Find::ONE.revealed(), |q, c| q.chars(c).has_subtype(dragon))?;
    Ok(())
}

/// "That player loses `LIFE` life, searches their library for a card, puts it into their hand, then shuffles" (CR 119.3, 701.23) as
/// a player's draw-step trigger's whole effect: the player whose draw step it is does all of it, the life lost first. Mornsong Aria
/// and Maralen of the Mornsong print it (3 life each).
pub fn lose_life_then_tutor_a_card<const LIFE: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    if !g.state().in_game(player) {
        return Ok(());
    }
    g.lose_life(player, LIFE);
    g.end_sentence();
    find_to_hand(g, player, item.object, crate::select::CARD, false)?;
    Ok(())
}

/// "Search your library for [`rule`], put it onto the battlefield [tapped], then shuffle" (CR 701.23): the permanents that
/// arrived. The basic land fetches (`select::BASIC_LAND_CARD`) and Crop Rotation (`select::LAND_CARD`) print it.
pub fn find_to_battlefield(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection, tapped: bool) -> Result<Vec<ObjectId>, Suspend> {
    let to = if tapped { SearchDestination::BattlefieldTapped } else { SearchDestination::Battlefield };
    let found = find_by(g, player, source, to, rule, false)?;
    onto_battlefield(g, player, found, tapped)
}

/// "Search your library for a permanent card, put it onto the battlefield, then shuffle" (CR 701.23, 701.24). A permanent card
/// is an artifact, battle, creature, enchantment, land or planeswalker card (CR 110.4a), so "permanent card" is a stated quality
/// and the search may find none (CR 701.23b). The card enters untapped and is not revealed (CR 701.23e). Planar Bridge and
/// Tezzeret, Artifice Master's emblem print it.
pub fn search_for_a_permanent_card_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = crate::select::cards(crate::select::up_to(1)).with(crate::select::PERMANENT_CARD).called("permanent card");
    find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

/// "Search your library for a creature card with mana value equal to the number of [kind] counters on this, put it onto the
/// battlefield, then shuffle" (CR 701.23, 202.3): the counters are counted as this is carried out, those of a source that has left as
/// it last existed (CR 608.2h). `KIND` is the counter's place in `CounterKind::ALL`. Yisan, the Wanderer Bard (verse) and
/// Hibernation's End (age) print it.
pub fn search_for_a_creature_of_its_counters_to_battlefield<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::ALL[KIND]).max(0) as u32;
    let rule = crate::select::CREATURE_CARD.with(crate::select::mana_value_exactly(counters));
    find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

/// "Search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle." (CR 701.23, 701.24)
/// as a whole spell or ability effect: fewer may be found, or none, and the library is shuffled either way. Encroaching
/// Dragonstorm, New Generations Technique and Ordeal of Nylea print it.
pub fn search_for_two_basic_lands_onto_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, crate::select::basic_land_cards(crate::select::up_to(2)), true)?;
    Ok(())
}

/// "Search your library for [`rule`], put it onto the battlefield tapped, then shuffle and you gain `life` life." (CR 701.23, 701.24,
/// 119.3) as an ability's whole effect: the life is gained after the shuffle, whether or not a card was found (CR 701.23b). Brokers
/// Hideout, Cabaretti Courtyard, Obscura Storefront and Riveteers Overlook print it, each for a basic land card of three types.
pub fn find_to_battlefield_tapped_then_gain_life(g: &mut dyn Game, item: &StackItem, rule: Selection, life: i32) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, rule, true)?;
    g.gain_life(item.controller, life);
    Ok(())
}

/// "Search your library for a card named [`card`], put it onto the battlefield [tapped], then shuffle." (CR 701.23, 701.24) as an
/// ability's whole effect: a card with that name (CR 201.2a), which may be left unfound (CR 701.23b); the library is shuffled either
/// way. Angel's Herald, Behemoth's Herald, Demon's Herald and Dragon's Herald print it, and Magitek Infantry with "tapped".
pub fn search_for_a_card_named_to_battlefield(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, tapped: bool) -> Result<(), Suspend> {
    let rule = crate::select::cards(crate::select::up_to(1)).with(crate::select::named(g.card_id(card)));
    find_to_battlefield(g, item.controller, item.object, rule, tapped)?;
    Ok(())
}

/// "Search your library for [`kind`] with mana value equal to 1 plus the sacrificed [permanent]'s mana value, put it onto the
/// battlefield, then shuffle." (CR 701.23, 202.3) as the effect of an ability whose cost sacrificed one permanent: that permanent is
/// read as it last was on the battlefield (CR 608.2h), so a token that copies nothing counts as 0 and a copy as what it copied. The
/// search may find nothing (CR 701.23b); the library is shuffled either way. Birthing Pod and Prime Speaker Vannifar (a creature
/// card), Repurposing Bay and Oswald Fiddlebender (an artifact card) print it.
pub fn search_for_one_more_than_the_sacrificed_to_battlefield(g: &mut dyn Game, item: &StackItem, kind: Selection) -> Result<(), Suspend> {
    let Some(&sacrificed) = g.cost_objects(item).first() else { return Ok(()) };
    let wanted = g.mana_value(sacrificed) + 1;
    find_to_battlefield(g, item.controller, item.object, kind.with(crate::select::mana_value_exactly(wanted)), false)?;
    Ok(())
}

/// "Search your library for a [subtype] permanent card with mana value N or less, put it onto the battlefield, then shuffle."
/// (CR 701.23, 701.24) as an ability's whole effect. `SUBTYPE` is the subtype's `lands::sub` number, read through the words of the
/// asking text (CR 612.2); the card may be any permanent card (CR 110.4a), untapped as it enters. The search of a hidden zone may
/// find nothing (CR 701.23b), and the library is shuffled either way. Cateran Persuader (a Mercenary, N = 1) and Ramosian Sergeant
/// (a Rebel, N = 2) print it, and so do the other Mercenary and Rebel abilities of their size.
pub fn search_for_a_subtype_permanent_to_battlefield<const SUBTYPE: u16, const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    search_for_a_subtype_permanent_with_mana_value_at_most(g, item, crate::lands::printed(SUBTYPE), N)
}

/// `search_for_a_subtype_permanent_to_battlefield` with the limit `n` known only as the ability resolves: Lin Sivvi, Defiant
/// Hero's "a Rebel permanent card with mana value X or less" passes the X paid (CR 107.3). `subtype` is the printed word, read
/// through the asking text's words (CR 612.2).
pub fn search_for_a_subtype_permanent_with_mana_value_at_most(g: &mut dyn Game, item: &StackItem, subtype: Subtype, n: u32) -> Result<(), Suspend> {
    let rule = crate::select::cards(crate::select::up_to(1))
        .with(crate::select::subtype_card(subtype))
        .with(crate::select::PERMANENT_CARD)
        .with(crate::select::mana_value_at_most(n));
    find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

/// "Any number of Dragon creature cards" (CR 205.3m, 701.23b).
const DRAGON_CREATURE_CARDS: Selection =
    Selection::of(crate::select::ANY_NUMBER, &[crate::select::CREATURE, crate::select::subtype_card(Subtype::Dragon)]).called("Dragon creature");

/// "Search your library for any number of Dragon creature cards, put them onto the battlefield, then shuffle." (CR 701.23, 701.24): cards
/// that are both, the type read through the source's words (CR 612.2); none, some or all may be found (CR 701.23b), and they enter all
/// at once, untapped, under the searching player's control. Sarkhan, Dragonsoul and Sarkhan Unbroken print it.
pub fn put_any_number_of_dragon_creature_cards_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, DRAGON_CREATURE_CARDS, false)?;
    Ok(())
}

/// "You may sacrifice [`what`]. If you do, search your library for [`rule`], put them onto the battlefield tapped, then
/// shuffle." (CR 701.21a, 701.23, 701.24): declining is the empty answer to an up-to-one choice, and only a sacrifice that
/// happened lets the search happen. Fewer cards than `rule` allows may be found, or none, and the library is shuffled whenever
/// it is searched. `what` is up to one of the controller's permanents, `select::land_cards(select::up_to(1))` for a land.
/// Larval Scoutlander (a land or Lander) and Springbloom Druid (a land) print it.
pub fn may_sacrifice_to_find_to_battlefield_tapped(g: &mut dyn Game, item: &StackItem, what: Selection, rule: Selection) -> Result<(), Suspend> {
    let you = item.controller;
    // "If you do" is what was actually sacrificed (CR 608.2c), not what was chosen.
    if crate::effects::may_sacrifice(g, you, item.object, what)?.is_empty() {
        return Ok(());
    }
    find_to_battlefield(g, you, item.object, rule, true)?;
    Ok(())
}

/// "Search your library for [`rule`], put it into your graveyard, then shuffle" (CR 701.23). Entomb (`select::CARD`) and
/// Goblin Engineer (`select::ARTIFACT_CARD`) print it.
pub fn find_to_graveyard(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection) -> Result<Vec<ObjectId>, Suspend> {
    let found = find_by(g, player, source, SearchDestination::Graveyard, rule, false)?;
    Ok(into_graveyard(g, player, &found))
}

/// "Search your library for up to two basic land cards and/or Gate cards, put them onto the battlefield tapped, then shuffle."
/// (CR 205.3i, 701.23, 701.24): any mix of the two, the subtype read through the words of the source (CR 612.2). Circuitous Route
/// and Explore the Underdark print it.
pub fn search_for_up_to_two_basic_lands_and_gates_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = crate::select::cards(crate::select::up_to(2)).with(crate::select::basic_land_or_subtype(Subtype::Gate)).called("basic land or Gate");
    find_to_battlefield(g, item.controller, item.object, rule, true)?;
    Ok(())
}

/// "Search your library for a card, put that card into your graveyard, then shuffle" (CR 701.23): the spell or ability effect
/// itself. Entomb and Vile Entomber print it.
pub fn search_for_a_card_to_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_graveyard(g, item.controller, item.object, crate::select::CARD)?;
    Ok(())
}

/// "Search your library for [`rule`], [reveal it,] then shuffle and put that card on top" (CR 701.23). Vampiric Tutor
/// (`select::CARD`) and Worldly Tutor (`select::CREATURE_CARD`, revealed) print it.
///
/// Where `rule` finds several ("then shuffle and put those cards on top in any order": Goblin Recruiter, Dwarven Recruiter), the
/// player orders them (CR 401.4, `ask_library_order`), the first highest, and the cards come back in that order. The found cards are
/// not part of the shuffle (CR 701.24b), so the order is asked first and nothing is asked between the shuffle and the cards going
/// on top (`shuffle_and_put_on_top`).
pub fn find_to_top(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection, reveal: bool) -> Result<Vec<ObjectId>, Suspend> {
    let found = find_by(g, player, source, SearchDestination::TopOfLibrary, rule, reveal)?;
    let order = ask_library_order(g, player, source, &found, DestinationKind::LibraryTop)?;
    Ok(shuffle_and_put_on_top(g, player, &order))
}

/// "You may search your library for [`rule`], reveal it, then shuffle and put that card on top" (CR 701.23) as a whole ability:
/// `ask` first, by `ask_may_search`, and a declined search looks at nothing and shuffles nothing. Silver Deputy (a basic land card or
/// a Desert card), Compass Gnome (a basic land card or Cave card), Forerunner of the Heralds and Merrow Harbinger (a Merfolk card)
/// print it.
pub fn may_search_to_top(g: &mut dyn Game, item: &StackItem, ask: &'static Question, rule: Selection) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, ask)? {
        find_to_top(g, item.controller, item.object, rule, true)?;
    }
    Ok(())
}

/// "You may search your library for [`rule`], reveal it, put it into your hand, then shuffle" (CR 701.23, 701.20a) as a whole ability:
/// `ask` first, by `ask_may_search`, and a declined search looks at nothing and shuffles nothing. Goblin Matron (a Goblin card),
/// Trinket Mage (an artifact card with mana value 1 or less), Heliod's Pilgrim (an Aura card) and Hunting Cheetah (a Forest card)
/// print it.
pub fn may_search_to_hand(g: &mut dyn Game, item: &StackItem, ask: &'static Question, rule: Selection) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, ask)? {
        find_to_hand(g, item.controller, item.object, rule, true)?;
    }
    Ok(())
}

/// "You may search your library for a Merfolk card, reveal it, then shuffle and put that card on top" (CR 701.23):
/// `may_search_to_top` for a card with the subtype Merfolk, read through the words of the ability's source (CR 612.2). Forerunner of
/// the Heralds and Merrow Harbinger print it.
pub fn may_search_for_a_merfolk_card_to_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const ASK: Question = Question::new(
        "SearchLibrary",
        "search your library for a Merfolk card?",
        "Reveal it, then shuffle and put that card on top of your library",
        "Search",
        "Don't search",
    );
    const MERFOLK_CARD: Selection = Selection::of(crate::select::up_to(1), &[crate::select::subtype_card(Subtype::Merfolk)]).called("Merfolk");
    may_search_to_top(g, item, &ASK, MERFOLK_CARD)
}

/// "You may search your library for [`count`] cards named [`card`], reveal them, put them into your hand, then shuffle" (CR 701.23,
/// 201.2a): `may_search_to_hand` for cards with that name, fewer or none of which may be found (CR 701.23b). Avarax, Daru Cavalier,
/// Embermage Goblin and Tempest Hawk print it of one, Howling Wolf of up to three, Battalion Foot Soldier and Legion Conquistador of any number.
pub fn may_search_for_cards_named_to_hand(
    g: &mut dyn Game,
    item: &StackItem,
    card: &'static CardDef,
    count: crate::select::Count,
    ask: &'static Question,
) -> Result<(), Suspend> {
    let rule = crate::select::cards(count).with(crate::select::named(g.card_id(card)));
    may_search_to_hand(g, item, ask, rule)
}

/// "Search your [`zones`] and/or library for [`rule`]" (CR 701.23, 701.23a-b): the cards found, and whether the library was
/// searched, for the "if you search your library this way, shuffle" that follows. The player chooses first whether to search
/// the library (`ask`, by `ask_may_search`, a search the effect can't cause being declined). If they do, `zones` and the
/// library are searched together: one selection over the cards of all of them that `rule` allows, so the one card of "a [quality]
/// card" may be taken from any, having seen all (the library is searched whatever is found, and the caller shuffles it). If
/// they don't, only `zones` are searched: with a hidden one among them (a hand) whenever they hold a card, and otherwise
/// only when a card there fits (CR 400.2). A card may be left unfound only in a
/// hidden zone (CR 701.23b): searched alone, public zones such as the graveyard must give up a card that fits, so an
/// "up to" count there is "as many as there are". The cards are left where they were found for the caller to move.
/// Last Light of Durin's Day (a Dragon card from the hand, onto the battlefield), Vision Quest (an artifact creature card
/// from the graveyard, onto the battlefield), Say Its Name (a card named Altanak, the Thrice-Called, from the graveyard, hand
/// and/or library, onto the battlefield) and Delivery Moogle (an artifact card from the graveyard, into the hand) print it;
/// Aether Searcher (a card with a noted name, cast) searches the hand.
pub fn search_zone_and_or_library(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    zones: &[Zone],
    destination: SearchDestination,
    purpose: Purpose,
    ask: &'static Question,
    rule: Selection,
) -> Result<(Vec<ObjectId>, bool), Suspend> {
    if ask_may_search(g, player, source, ask)? {
        let found = search_with(g, player, player, source, destination, rule, zones)?;
        return Ok((found, true));
    }
    let cards: Vec<ObjectId> = zones.iter().flat_map(|&zone| g.state().zone(zone).iter().copied()).filter(|&c| g.obj(c).is_card()).collect();
    // A hidden zone (the hand) with a card in it is searched even when no card there fits: skipped, it would tell the other
    // seats there is one (CR 400.2).
    let hidden = zones.iter().any(|zone| zone.kind().is_hidden());
    let any = zones.iter().any(|&zone| zone.kind().is_hidden() && !g.state().zone(zone).is_empty())
        || cantrip_api::select::first_answer(&*g, &rule, player, source, &cards, true).is_some_and(|taken| !taken.is_empty());
    let rule = match rule.count {
        crate::select::Count::UpTo(n) if !hidden => rule.taking(crate::select::as_many_as_can(n)),
        _ => rule,
    };
    // To find a card isn't to put it anywhere: one that can't be may be found (CR 701.23).
    let found = if any { crate::choose::select_whether_or_not_it_can_enter(g, player, source, purpose, cards, rule)? } else { Vec::new() };
    Ok((found, false))
}

/// "Search your [`zones`] and/or library for [`rule`] and put it/them onto the battlefield. If you search your library this way,
/// shuffle." (CR 701.23, 701.24): `search_zone_and_or_library` for the cards, those found (if any) put onto the battlefield
/// together (CR 110.2a) under the player's control, and the library shuffled afterwards if it was searched, found or not. Last Light of
/// Durin's Day (a Dragon card from the hand) and Say Its Name print it for one card, as do Dark Supplicant, Gate to the Afterlife and
/// Mishra, Artificer Prodigy; Agency Outfitter (a card named Magnifying Glass and/or a card named Thinking Cap) for up to two.
pub fn search_zone_and_or_library_onto_battlefield(g: &mut dyn Game, player: PlayerId, source: ObjectId, zones: &[Zone], ask: &'static Question, rule: Selection) -> Result<(), Suspend> {
    let (found, searched_library) = search_zone_and_or_library(g, player, source, zones, SearchDestination::Battlefield, Purpose::PutOntoBattlefield, ask, rule)?;
    if !found.is_empty() {
        g.put_all_onto_battlefield(&found.iter().map(|&card| (card, player)).collect::<Vec<_>>())?;
    }
    g.end_sentence();
    if searched_library {
        g.shuffle(player);
    }
    Ok(())
}

/// "Search your library and/or graveyard for [`rule`], reveal it, and put it into your hand. If you search your library
/// this way, shuffle." (CR 701.23, 701.20a, 701.24): `search_zone_and_or_library` with `zones`, the cards found revealed
/// and put into the hand together, and the library shuffled only when it was actually searched - a graveyard-only search
/// is no library search and shuffles nothing. Delivery Moogle (an artifact card with mana value 2 or less) and Captain
/// Kirk, Boldly Going (a basic land card or a card named Starship Enterprise) print it.
pub fn search_zone_and_or_library_to_hand(g: &mut dyn Game, player: PlayerId, source: ObjectId, zones: &[Zone], ask: &'static Question, rule: Selection) -> Result<(), Suspend> {
    let (found, searched_library) = search_zone_and_or_library(g, player, source, zones, SearchDestination::Hand, Purpose::PutIntoHand, ask, rule)?;
    g.reveal(player, &found);
    put_found_into_hand(g, player, &found, true);
    if searched_library {
        g.shuffle(player);
    }
    Ok(())
}

/// The cards found put into the hand, then the library shuffled.
fn into_hand(g: &mut dyn Game, player: PlayerId, found: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
    let moved = put_found_into_hand(g, player, found, revealed);
    g.shuffle(player);
    moved
}

/// The cards a search found put into `player`'s hand together (CR 701.23, 101.4), by the instruction that reveals them when
/// the search says "reveal it" (CR 701.20a: `Game::move_together_revealed`, the cards shown with `reveal` first); no
/// shuffle. The new objects, in order, of those that arrived in a hand, as `Game::return_to_hand` returns them: a commander
/// found and put into the command zone instead (CR 903.9b) is no "card put into your hand this way". `find_to_hand` uses it,
/// and Delivery Moogle after `search_zone_and_or_library`, whose library is shuffled only if it was searched.
pub fn put_found_into_hand(g: &mut dyn Game, player: PlayerId, found: &[ObjectId], revealed: bool) -> Vec<ObjectId> {
    let moves: Vec<(ObjectId, Zone)> = found.iter().map(|&c| (c, Zone::hand(player))).collect();
    let moved = if revealed { g.move_together_revealed(&moves, MoveReason::Search) } else { g.move_together(&moves, MoveReason::Search) };
    moved.into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Hand)).collect()
}

fn into_graveyard(g: &mut dyn Game, player: PlayerId, found: &[ObjectId]) -> Vec<ObjectId> {
    let moves: Vec<(ObjectId, Zone)> = found.iter().map(|&c| (c, Zone::graveyard(player))).collect();
    let moved = g.move_together(&moves, MoveReason::Search);
    g.shuffle(player);
    moved
}

fn onto_battlefield(g: &mut dyn Game, player: PlayerId, found: Vec<ObjectId>, tapped: bool) -> Result<Vec<ObjectId>, Suspend> {
    // All the cards found enter at the same time (CR 110.2a, 701.23): each sees the others already there, as a landfall-like
    // "if you control N other Forests" does (Roiling Canopy).
    let arrived = g.put_all_onto_battlefield_by(&found.into_iter().map(|c| (c, player, tapped, player)).collect::<Vec<_>>(), &[])?;
    g.shuffle(player);
    Ok(arrived)
}

/// "Then shuffle and put those cards on top" (CR 701.24b), `cards` of `player`'s library in their order, the first highest: the
/// cards as they are on top. It is a single action (the Vampiric Tutor ruling of 2016-06-08; `Game::settle_once`), so a library
/// played with its top card revealed shows only the card that ends on top. The card revealed on top as this begins becomes a new object as it is reordered (CR
/// 701.20d): one of `cards`, it does so before the shuffle, while it can still be followed. The searches to the top and
/// Lim-Dul's Vault do it.
pub fn shuffle_and_put_on_top(g: &mut dyn Game, player: PlayerId, cards: &[ObjectId]) -> Vec<ObjectId> {
    let mut cards = cards.to_vec();
    g.settle_once(&mut |g| {
        let top = g.state().library_top(player);
        if let Some(at) = cards.iter().position(|&card| Some(card) == top) {
            // Put where it already is: no order changes, and the top card is it, as the object it is now.
            g.arrange_library(player, &[cards[at]], &[]);
            cards[at] = g.state().library_top(player).expect("the card just put on top");
        }
        g.shuffle(player);
        if !cards.is_empty() {
            g.arrange_library(player, &cards, &[]);
        }
    });
    cards
}

/// What a library search looks for (CR 701.23): how many cards, whether finding fewer is allowed, whether the cards
/// found are revealed. `Find::ONE` is "a [quality] card", which a player may fail to find (CR 701.23b); `Find::ANY` is
/// "a card" with nothing to fail at, so the searcher must take one. Kept for existing cards; new cards say what they look
/// for with a rule from `crate::select` and search with `search` or the `find_to_*` wrappers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Find {
    pub count: u32,
    pub optional: bool,
    pub reveal: bool,
}

impl Find {
    /// "Search your library for a [quality] card": one card, which may not be found.
    pub const ONE: Find = Find { count: 1, optional: true, reveal: false };
    /// "Search your library for a card": one card, taken if there is any.
    pub const ANY: Find = Find { count: 1, optional: false, reveal: false };
    /// The cards found are revealed ("reveal it").
    pub const fn revealed(self) -> Find {
        Find { reveal: true, ..self }
    }
    /// Up to `count` cards instead of one.
    pub const fn up_to(self, count: u32) -> Find {
        Find { count, ..self }
    }
}

fn find(g: &mut dyn Game, player: PlayerId, source: ObjectId, destination: SearchDestination, find: Find, eligible: impl Fn(&dyn Query, ObjectId) -> bool) -> Result<Vec<ObjectId>, Suspend> {
    let found = search_library(g, player, player, source, destination, find.count, find.optional, eligible)?;
    if find.reveal {
        g.reveal(player, &found);
    }
    Ok(found)
}

/// "[Player] may search their library for [cards] ..." (CR 701.23, 101.2): whether `player` searches, asked with `question`
/// (verb `SearchLibrary`, the search worded). Not asked, and false, when the spell or ability can't cause the search
/// (`Game::may_search`: Ashiok, Dream Render's ruling, "your opponents can't choose to search, so they won't shuffle").
/// Every "may search" is asked here, and the search recipe (with its "then shuffle") runs only on true, so a declined or
/// forbidden search shuffles nothing. Stoneforge Mystic, Trinket Mage, Golos, Tireless Pilgrim and the basic-land fetches of
/// Path to Exile and Ghost Quarter (`lands::may_fetch_basic`) ask it.
pub fn ask_may_search(g: &mut dyn Game, player: PlayerId, source: ObjectId, question: &'static Question) -> Result<bool, Suspend> {
    if !g.may_search(player, player) {
        return Ok(false);
    }
    crate::effects::ask_may(g, player, source, Purpose::Ask(question))
}

const SEARCH_FOR_A_CREATURE_ONTO_THE_BATTLEFIELD: Question = Question::new(
    "SearchLibrary",
    "search your library for a creature card?",
    "Put it onto the battlefield, then shuffle",
    "Search",
    "Don't search",
);

/// "You may search your library for a creature card, put it onto the battlefield, then shuffle" (CR 701.23, 701.24): asked first, and
/// declining searches and shuffles nothing. The search may find nothing (CR 701.23b), and it still shuffles. The emblems of
/// Garruk, Caller of Beasts and Garruk, Unleashed print it.
pub fn may_search_for_a_creature_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    player_may_search_for_a_creature_onto_the_battlefield(g, item.controller, item.object)
}

/// "[`player`] may search their library for a creature card, put that card onto the battlefield, then shuffle": the same, where the
/// player who searches need not be the ability's controller - Pattern of Rebirth's "that creature's controller". The card enters
/// under `player`'s control; `source` is what the search is asked for.
pub fn player_may_search_for_a_creature_onto_the_battlefield(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    if ask_may_search(g, player, source, &SEARCH_FOR_A_CREATURE_ONTO_THE_BATTLEFIELD)? {
        find_to_battlefield(g, player, source, crate::select::CREATURE_CARD, false)?;
    }
    Ok(())
}

/// "A card named [name]" for a search (CR 201.2a, 701.23): `(may, ask, rule)`, the two questions of "You may search your library
/// and/or graveyard for a card named [name]" and the rule that finds the card by any of its names wherever it is (`partner_with::named`).
/// `may` and `ask` are for `may_search_library_and_or_graveyard_named_to_hand`; a search that is not a "may" uses `ask` and `rule`
/// alone with `search_zone_and_or_library_to_hand`. Expands to a block: use it inside a function, as `let (may, ask, rule) = ...`.
#[macro_export]
macro_rules! named_card_search {
    ($name:literal) => {{
        use $crate::partner_with::api::{select::part, Choice, Query, Question, SelectFn, Verdict};
        const MAY: Question = Question::new(
            "SearchLibrary",
            concat!("search your library and/or graveyard for ", $name, "?"),
            "Reveal it and put it into your hand",
            "Search",
            "Don't search",
        );
        const ASK: Question = Question::new(
            "SearchLibrary",
            concat!("search your library and graveyard for ", $name, "?"),
            "Reveal it and put it into your hand, then shuffle. If you don't, you search only your graveyard and must take a card that fits",
            "Search both",
            "Graveyard only",
        );
        fn named(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
            $crate::partner_with::named(q, choice, $name)
        }
        const PART: $crate::select::Part = part(&(named as SelectFn), 0, concat!("named ", $name));
        (&MAY, &ASK, $crate::select::cards($crate::select::up_to(1)).with(PART))
    }};
}

/// "You may search your library and/or graveyard for a card named [name], reveal it, and put it into your hand. If you search your
/// library this way, shuffle." (CR 701.23, 701.20a, 701.24): asked first with `may`, and declining searches and shuffles nothing. It is
/// a plain "may" and not `ask_may_search`: the graveyard can be searched even when the library can't (CR 101.2: Ashiok, Dream Render).
/// Then `search_zone_and_or_library_to_hand` searches the graveyard and, if `ask` ("Search both" or "Graveyard only") says so, the
/// library too, so the library is shuffled only when it was searched. `named_card_search!` gives `may`, `ask` and `rule` for a
/// name. Ajani's Aid, Angrath's Fury and Ashiok's Forerunner print it, each for its own name. The same sentence without "you may"
/// (Tower Winder, Chandra's Outburst) is `search_zone_and_or_library_to_hand` alone, with the macro's `ask` and `rule`.
pub fn may_search_library_and_or_graveyard_named_to_hand(g: &mut dyn Game, player: PlayerId, source: ObjectId, may: &'static Question, ask: &'static Question, rule: Selection) -> Result<(), Suspend> {
    if !crate::effects::ask_may(g, player, source, Purpose::Ask(may))? {
        return Ok(());
    }
    search_zone_and_or_library_to_hand(g, player, source, &[Zone::graveyard(player)], ask, rule)
}

/// "Search [`owner`]'s graveyard, hand, and library for [`count`, or all] cards with [a name `named` accepts] and exile them. That
/// player shuffles" (CR 701.23, 406.2): how many of the cards found reached exile from the hand, for what "for each card
/// exiled from their hand this way" gives after the shuffle. One search of the three zones (CR 701.23a): `searcher` looks
/// at every card in all of them - the whole hand and the whole library, whether or not they hold a card of the name and
/// however many the graveyard could supply - and then finds the cards, the count shared among the zones, so where the
/// cards are taken from is chosen having seen them all. Asked whenever the zones hold a card, which every seat can count.
/// The cards of the name are not all to be found: the count says how many may be (CR 701.23b), but for the ones in `must`,
/// which are found whatever the searcher chooses and are not offered to them. Everything found is exiled at once, each to
/// its owner's exile, and `owner` shuffles whether or not anything was found; a card a replacement sent elsewhere is not
/// counted. A library search the spell or ability can't cause (`Game::may_search`) leaves the library out and the graveyard
/// and hand searched.
fn exile_named_from_graveyard_hand_and_library(
    g: &mut dyn Game,
    searcher: PlayerId,
    owner: PlayerId,
    source: ObjectId,
    count: crate::select::Count,
    named: impl Fn(&dyn Query, ObjectId) -> bool,
    must: Vec<ObjectId>,
) -> Result<u32, Suspend> {
    let graveyard_and_hand = [Zone::graveyard(owner), Zone::hand(owner)];
    let shown: Vec<ObjectId> = graveyard_and_hand.iter().flat_map(|&zone| g.state().zone(zone).iter().copied()).filter(|&c| g.obj(c).is_card()).chain(searched_cards(g, owner)).collect();
    let eligible: Vec<ObjectId> = shown.iter().copied().filter(|&c| named(g, c) && !must.contains(&c)).collect();
    let rule = Selection::listed(count, &shown, eligible);
    let search = LibrarySearch { searcher, library: owner };
    let found = g.searching(&[search], &mut |g| {
        let mut found = must.clone();
        found.extend(find_among(g, search, source, SearchDestination::Exile, rule.clone(), &graveyard_and_hand)?);
        Ok(vec![found])
    })?;
    let found = found.concat();
    let from_hand: Vec<bool> = found.iter().map(|&c| g.obj(c).zone == Zone::hand(owner)).collect();
    let moves: Vec<(ObjectId, Zone)> = found.iter().map(|&c| (c, Zone::exile(g.obj(c).owner))).collect();
    let moved = g.move_together(&moves, MoveReason::Exile);
    g.shuffle(owner);
    // Only one that actually reached exile from the hand counts: a replacement may have sent one elsewhere.
    Ok(moved.iter().zip(from_hand).filter(|&(&c, hand)| hand && g.obj(c).zone.is(ZoneKind::Exile)).count() as u32)
}

/// "Search [`owner`]'s graveyard, hand, and library for any number of cards with the same name as" an object whose `names` the
/// caller read before it moved (`object_names`: CR 608.2h, the object as it last existed, since a move makes a new object,
/// CR 400.7, and a card's copy, face-down or transformed state is gone with it) "and exile them.
/// That player shuffles, then draws a card for each card exiled from their hand this way" (CR 701.23, 701.23a, 406.2): the
/// search of `exile_any_number_named_from_graveyard_hand_and_library`, then `owner` draws by its count. Deadly Cover-Up (the
/// owner of a card it exiled), The End (the controller of the permanent it exiled) and Test of Talents (the controller of the
/// spell it countered) print it.
pub fn exile_same_name_from_graveyard_hand_and_library(g: &mut dyn Game, searcher: PlayerId, owner: PlayerId, source: ObjectId, names: &[&'static str]) -> Result<(), Suspend> {
    let from_hand = exile_any_number_named_from_graveyard_hand_and_library(g, searcher, owner, source, names)?;
    g.draw(owner, from_hand);
    Ok(())
}

/// "Search [`owner`]'s graveyard, hand, and library for any number of cards with [one of `names`] and exile them. That player
/// shuffles": how many of the cards found reached exile from the hand, for what "for each card exiled from their hand this
/// way" gives after the shuffle. `searcher` (the spell's controller) searches all three zones at once
/// (`exile_named_from_graveyard_hand_and_library`), and may leave cards of the name. A card matches by sharing one of
/// `names` (CR 201.2). Necromentia (a token for each), Deadly Cover-Up, The End and Test of Talents (a card drawn for each:
/// `exile_same_name_from_graveyard_hand_and_library`) print it.
pub fn exile_any_number_named_from_graveyard_hand_and_library(
    g: &mut dyn Game,
    searcher: PlayerId,
    owner: PlayerId,
    source: ObjectId,
    names: &[&'static str],
) -> Result<u32, Suspend> {
    let has_name = |q: &dyn Query, c: ObjectId| object_names(q, c).iter().any(|n| names.contains(n));
    exile_named_from_graveyard_hand_and_library(g, searcher, owner, source, crate::select::ANY_NUMBER, has_name, Vec::new())
}

/// "Search [`owner`]'s graveyard, hand, and library for all cards with [one of `names`] and exile them. Then that player
/// shuffles" (CR 701.23, 201.2a): as `exile_any_number_named_from_graveyard_hand_and_library`, but the cards of the name in the
/// graveyard, a public zone, are all found; the searcher chooses any number of those in the hand and the library, hidden
/// zones where cards with a stated quality need not be found (CR 701.23b, whose example is Splinter's search). Extirpate prints
/// it, and so do Splinter, Eradicate and Quash.
pub fn exile_all_named_from_graveyard_hand_and_library(
    g: &mut dyn Game,
    searcher: PlayerId,
    owner: PlayerId,
    source: ObjectId,
    names: &[&'static str],
) -> Result<u32, Suspend> {
    let has_name = |q: &dyn Query, c: ObjectId| object_names(q, c).iter().any(|n| names.contains(n));
    let must: Vec<ObjectId> = g.state().graveyard_cards(owner).filter(|&c| has_name(g, c)).collect();
    exile_named_from_graveyard_hand_and_library(g, searcher, owner, source, crate::select::ANY_NUMBER, has_name, must)
}

/// "Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile
/// them. Then that player shuffles." - the effect of the resolving `item`, whose first target is the opponent. The name is
/// chosen as it resolves, not as it was put on the stack (CR 608.2c), and may be any card name, a basic land's included
/// (CR 201.4a). The controller searches the three zones at once (`exile_named_from_graveyard_hand_and_library`), seeing
/// every card in them, and finds up to four with the name in all, from whichever zones they choose (a player need not take
/// them all, CR 701.23b); everything found is exiled at once and the owner shuffles (CR 701.23, 406.2). An opponent no
/// longer a legal target means nothing happens (CR 608.2b). Ancient
/// Vendetta and The Rise of Sozin's chapter II print it.
pub fn exile_up_to_four_named_from_graveyard_hand_and_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_up_to_four_named(g, item)?;
    Ok(())
}

/// "Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile
/// them. That player shuffles, then draws a card for each card exiled from their hand this way" (CR 701.23, 406.2): the
/// search of `exile_up_to_four_named_from_graveyard_hand_and_library`, then the owner draws one card for each found card that
/// actually reached exile from their hand (a replacement may have sent one elsewhere). The Stone Brain prints it; Deadly
/// Cover-Up and The End draw by the same count (`exile_same_name_from_graveyard_hand_and_library`).
pub fn exile_up_to_four_named_and_draw_for_each_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some((owner, from_hand)) = exile_up_to_four_named(g, item)? {
        g.draw(owner, from_hand);
    }
    Ok(())
}

/// The search both make: the owner searched and how many cards reached exile from their hand, or `None` when the target
/// opponent is no longer a legal target (CR 608.2b).
fn exile_up_to_four_named(g: &mut dyn Game, item: &StackItem) -> Result<Option<(PlayerId, u32)>, Suspend> {
    let you = item.controller;
    let Some(owner) = crate::targets::player(g, item, 0) else { return Ok(None) };
    let name = g.ask(you, RequestKind::ChooseName { source: item.object, looked_at: Vec::new(), suggestion: None, kind: NameKind::ANY })?;
    // A card has "that name" when it is the card name chosen; with no name chosen nothing has it.
    let named = |q: &dyn Query, c: ObjectId| matches!(name, Answer::Name(Some(wanted)) if object_has_name(q, c, wanted));
    // Up to four in all, whichever zones they are found in.
    let from_hand = exile_named_from_graveyard_hand_and_library(g, you, owner, item.object, crate::select::up_to(4), named, Vec::new())?;
    Ok(Some((owner, from_hand)))
}

/// "Search your library for [cards], put them into your hand, then shuffle" (CR 701.23): the cards found, as they are
/// in the hand. Demonic Tutor (`Find::ANY`) and Expedition Map (`Find::ONE.revealed()`) print it. Kept for existing cards; new cards
/// use the `find_to_*` wrapper with a rule from `crate::select`.
pub fn search_to_hand(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    how: Find,
    eligible: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let found = find(g, player, source, SearchDestination::Hand, how, eligible)?;
    Ok(into_hand(g, player, &found, how.reveal))
}

/// "Search your library for an Aura or Equipment card, reveal it, put it into your hand, then shuffle" (CR 701.23). Open the
/// Armory and Birthright Boon (Kellan, the Fae-Blooded's Adventure) print it.
pub fn search_aura_or_equipment_to_hand(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Vec<ObjectId>, Suspend> {
    search_to_hand(g, player, source, Find::ONE.revealed(), |q, c| {
        let chars = q.chars(c);
        chars.has_subtype(Subtype::Aura) || chars.has_subtype(Subtype::Equipment)
    })
}

/// "Search your library for [cards], put them into your graveyard, then shuffle" (CR 701.23). Entomb and Goblin
/// Engineer print it. Kept for existing cards; new cards
/// use the `find_to_*` wrapper with a rule from `crate::select`.
pub fn search_to_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    how: Find,
    eligible: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let found = find(g, player, source, SearchDestination::Graveyard, how, eligible)?;
    Ok(into_graveyard(g, player, &found))
}

/// "Search your library for [cards], put them onto the battlefield [tapped], then shuffle" (CR 701.23): the permanents
/// that arrived. The fetch lands (Flooded Strand, Arid Mesa), Tinker and Natural Order print it. Kept for existing cards; new cards
/// use the `find_to_*` wrapper with a rule from `crate::select`.
pub fn search_to_battlefield(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    how: Find,
    tapped: bool,
    eligible: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let found = find(g, player, source, if tapped { SearchDestination::BattlefieldTapped } else { SearchDestination::Battlefield }, how, eligible)?;
    onto_battlefield(g, player, found, tapped)
}

/// "Search your library for [a card] and reveal it. Put it onto the battlefield tapped if it's a land card. Otherwise, put
/// it into your hand. Then shuffle." (CR 701.23, 701.20, 305.4): `how` is one card (`Find::ONE`, which may go unfound,
/// CR 701.23b; `.revealed()` for "and reveal it"), and the search tells the searcher where each kind of card goes
/// (`SearchDestination::LandTappedElseHand`). Whether it is a land card is read as it is in the library, where a
/// double-faced card has only its front face's characteristics (CR 712.6a). A land is put onto the battlefield tapped
/// under the searcher's control, which is not playing it (CR 305.4); any other card goes to the hand. The library is
/// shuffled whether or not a card was found. The card found, where it went. Archdruid's Charm's first mode prints it: it
/// is the library-search form of the split Nadu, Winged Wisdom and Nissa, Sage Animist make with the top card of the
/// library (untapped, after no search), and Treasure Chest's 20 makes for an artifact card with a "may".
pub fn search_land_tapped_else_hand(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    how: Find,
    eligible: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    debug_assert_eq!(how.count, 1, "the search finds a card: one card goes one way or the other");
    let found = find(g, player, source, SearchDestination::LandTappedElseHand, how, eligible)?;
    let went = match found.first() {
        Some(&land) if g.chars(land).is(CardType::Land) => Some(g.put_onto_battlefield_by(land, player, true, player)?),
        Some(&card) if how.reveal => g.move_together_revealed(&[(card, Zone::hand(player))], MoveReason::Search).first().copied(),
        Some(&card) => g.move_together(&[(card, Zone::hand(player))], MoveReason::Search).first().copied(),
        None => None,
    };
    g.shuffle(player);
    Ok(went)
}

/// "Search your library for [a card], then shuffle and put that card on top" (CR 701.23): the library is shuffled
/// and the card placed on top; it never changes zones. Enlightened Tutor and Vampiric Tutor print it. Kept for existing cards; new cards
/// use the `find_to_*` wrapper with a rule from `crate::select`.
pub fn search_to_top(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    how: Find,
    eligible: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let found = find(g, player, source, SearchDestination::TopOfLibrary, how, eligible)?;
    Ok(shuffle_and_put_on_top(g, player, &found))
}

/// What becomes of the cards looked at and not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    /// On the bottom of the library in a random order (CR 401.4): nobody is asked for an order.
    BottomRandom,
    /// On the bottom in any order the player chooses, the first highest of them and the last lowest.
    BottomChosen,
}

/// "Search your library for up to two [cards matching `rule`], reveal them, put one onto the battlefield tapped and the other into
/// your hand, then shuffle" (CR 701.23, 701.20, 701.24): the player finds none, one or two, or as many as `rule` allows (Boreas
/// Charger's "put one of them onto the battlefield tapped and the rest into your hand"). A lone card found goes onto the
/// battlefield tapped (the ruling); of more, the player says which one does, and the others go into the hand, revealed. The library
/// is shuffled whether or not anything was found, unless the search could not be made (CR 101.2). `rule` is what the cards must be
/// and how many. Bloomvine Regent's Claim Territory (basic Forest cards) and Troop of Ponies (basic land cards) print it.
pub fn search_two_one_onto_battlefield_tapped_other_into_hand(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    let you = item.controller;
    let found = search(g, you, you, item.object, SearchDestination::Found, rule)?;
    g.reveal(you, &found);
    let onto_battlefield = match found.len() {
        0 | 1 => found.clone(),
        _ => crate::choose::dealt_onto_the_battlefield(g, you, item.object, found.clone(), 1)?,
    };
    // One instruction, so both cards leave the library, the one entering and the one going to the hand, in one move (CR 101.4,
    // 608.2c).
    let onto: Vec<(ObjectId, PlayerId, bool, PlayerId)> = onto_battlefield.first().map(|&land| (land, you, true, you)).into_iter().collect();
    let to_hand: Vec<ObjectId> = found.iter().copied().filter(|c| !onto_battlefield.contains(c)).collect();
    g.put_onto_battlefield_and_into_hand(&onto, &to_hand, MoveReason::Search, true)?;
    g.shuffle(you);
    Ok(())
}

/// "Search your library for up to two [cards matching `rule`] and reveal them. Put one into your hand and the other into your
/// graveyard. Then shuffle" (CR 701.23, 701.20, 701.24): the player finds none, one or two. A lone card found goes into the hand; of
/// two, the player says which one goes into the hand and the other goes into the graveyard. Both move together in one instruction
/// (CR 101.4, 608.2c). The library is shuffled whether or not anything was found, and even when the search could not be made (`search`).
/// Fork in the Road (basic land cards) and Jarad's Orders (creature cards) print it.
pub fn search_two_one_into_hand_other_into_graveyard(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    one_into_hand_other_into_graveyard(g, item, rule, true)
}

/// "Search your library for two cards. Put one into your hand and the other into your graveyard. Then shuffle" (CR 701.23b,
/// 701.23d, 701.24): `search_two_one_into_hand_other_into_graveyard` for cards of no stated quality, which are not revealed -
/// the card in the hand stays hidden. Final Parting prints it.
pub fn search_two_cards_one_into_hand_other_into_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    one_into_hand_other_into_graveyard(g, item, crate::select::cards(crate::select::as_many_as_can(2)), false)
}

fn one_into_hand_other_into_graveyard(g: &mut dyn Game, item: &StackItem, rule: Selection, revealed: bool) -> Result<(), Suspend> {
    let you = item.controller;
    let found = search(g, you, you, item.object, SearchDestination::Found, rule)?;
    if revealed {
        g.reveal(you, &found);
    }
    let to_hand = match found.len() {
        0 | 1 => found.clone(),
        _ => crate::choose::select(g, you, item.object, Purpose::PutIntoHand, found.clone(), crate::select::cards(crate::select::exactly(1)))?,
    };
    let to_graveyard: Vec<ObjectId> = found.iter().copied().filter(|c| !to_hand.contains(c)).collect();
    found_into_graveyard_and_hand(g, you, &to_graveyard, &to_hand, revealed);
    g.shuffle(you);
    Ok(())
}

/// "Put [some of the cards found] into your graveyard and the rest into your hand" (CR 608.2c, 101.4): both move at once, one
/// instruction, so what watches "one or more" cards leave the library sees them once (CR 603.2c). `revealed` if the search
/// showed them (CR 701.20a). Gifts Ungiven, Realms Uncharted, Fork in the Road, Jarad's Orders and Final Parting print it.
pub fn found_into_graveyard_and_hand(g: &mut dyn Game, player: PlayerId, to_graveyard: &[ObjectId], to_hand: &[ObjectId], revealed: bool) {
    let moves: Vec<(ObjectId, Zone)> = to_hand
        .iter()
        .map(|&c| (c, Zone::hand(player)))
        .chain(to_graveyard.iter().map(|&c| (c, Zone::graveyard(g.obj(c).owner))))
        .collect();
    if revealed {
        g.move_together_revealed(&moves, MoveReason::Search);
    } else {
        g.move_together(&moves, MoveReason::Search);
    }
}

const BIN: Question = Question::new(
    "PutTopIntoGraveyard",
    "put it into your graveyard?",
    "The card you looked at stays on top of your library if you don't",
    "Put it into your graveyard",
    "Leave it on top",
);

/// "Look at the top card of your library. If it [passes `qualifies`], you may reveal it and put it into your hand." (CR 701.20a.)
/// The card is looked at whatever it is, and may be left unrevealed even if it qualifies. `reveal` is asked whatever the card
/// is, since asking only of one that qualifies would tell the other seats it does (CR 400.2): its words say the card must
/// qualify, and a yes to one that doesn't leaves it where it is. An empty library has nothing to look at. `qualifies` is
/// judged on the card looked at. Returns the card looked at and whether
/// it went to the hand. Herald's Horn, Traveling Botanist and Gathering Stone print it.
pub fn look_at_top_may_take(
    g: &mut dyn Game,
    item: &StackItem,
    reveal: &'static Question,
    qualifies: impl FnOnce(&mut dyn Game, ObjectId) -> bool,
) -> Result<Option<(ObjectId, bool)>, Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else {
        return Ok(None);
    };
    g.look_at(you, &[top]);
    // Asked whatever the card is, so that the other seats can't tell from the question whether it qualifies (CR 400.2); a yes
    // with a card that doesn't is a no.
    if crate::effects::ask_may(g, you, item.object, Purpose::Ask(reveal))? && qualifies(g, top) {
        g.reveal(you, &[top]);
        g.return_to_hand_revealed(&[top]);
        return Ok(Some((top, true)));
    }
    Ok(Some((top, false)))
}

/// "Look at the top card of your library. If it [passes `qualifies`], you may reveal it and put it into your hand. If you don't
/// put the card into your hand, you may put it into your graveyard." (CR 701.20a.) `look_at_top_may_take`, then, not put into
/// the hand, the card may go to the graveyard - no discard, no mill. Traveling Botanist (a land card) and Gathering Stone (a
/// card of the chosen type) print it.
pub fn look_at_top_may_take_else_bin(
    g: &mut dyn Game,
    item: &StackItem,
    reveal: &'static Question,
    qualifies: impl FnOnce(&mut dyn Game, ObjectId) -> bool,
) -> Result<(), Suspend> {
    if let Some((top, false)) = look_at_top_may_take(g, item, reveal, qualifies)?
        && crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&BIN))?
    {
        g.put_into_graveyard(&[top]);
    }
    Ok(())
}

/// "Look at the top `count` cards of your library. Put between `min` and `max` of them that pass `wanted` into your hand
/// and the rest on the bottom of your library" (CR 401.2, 701.20-ish "look"): `reveal` makes it "you may reveal". A
/// library with fewer cards shows what it has (CR 609.3), and `min` and `max` shrink to the cards that qualify. With
/// nothing qualifying the player is still asked, to see the cards (the look is the instruction, the taking only its
/// option), and the hand takes none. `wanted` may capture the words of the source's text (CR 612). The cards taken, as they are in the hand. Once Upon a Time and Narset, Parter of
/// Veils (one, revealed, random), Dig Through Time and Stock Up (two, chosen order) print it.
pub fn look_at_top(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    (min, max): (u32, u32),
    reveal: bool,
    wanted: impl Fn(&Chars) -> bool,
    rest: Rest,
) -> Result<Vec<ObjectId>, Suspend> {
    let looked = top_of_library(g, player, count);
    if looked.is_empty() {
        return Ok(Vec::new());
    }
    g.look_at(player, &looked);
    let takeable: Vec<ObjectId> = looked.iter().copied().filter(|&c| wanted(&g.chars(c))).collect();
    // At most the cards that qualify.
    let qualifying = takeable.len() as u32;
    let min = min.min(qualifying);
    let max = max.min(qualifying);
    let ask = RequestKind::DistributeCards {
        source,
        cards: looked.clone(),
        destinations: vec![
            Destination { kind: DestinationKind::Hand, min, max, eligible: takeable },
            Destination { kind: DestinationKind::LibraryBottom, min: 0, max: u32::MAX, eligible: looked.clone() },
        ],
        may_shuffle: false,
    };
    let (taken, bottom) = match g.ask(player, ask)? {
        Answer::Placements { placements, .. } => {
            (placements.first().cloned().unwrap_or_default(), placements.get(1).cloned().unwrap_or_default())
        }
        _ => (Vec::new(), Vec::new()),
    };
    let taken = if taken.is_empty() {
        taken
    } else {
        if reveal {
            g.reveal(player, &taken);
            g.return_to_hand_revealed(&taken)
        } else {
            g.return_to_hand(&taken)
        }
    };
    match rest {
        Rest::BottomChosen => g.arrange_library(player, &[], &bottom),
        Rest::BottomRandom => rest_to_bottom_in_random_order(g, player, &looked),
    }
    Ok(taken)
}

/// "Look at the top `N` cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the
/// rest on the bottom of your library in a random order." (CR 401.4, 701.20a) as an ability's whole effect (`look_at_top`): a
/// library with fewer cards shows what it has (CR 609.3); with no artifact card among them the cards are still looked at and all go
/// to the bottom. Tony Stark and Casey Jones, Jury-Rig Justiciar (4), Ashe, Princess of Dalmasca (5) and Adaptive Omnitool (6) print it.
pub fn look_for_an_artifact<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, N, (0, 1), true, |c| c.is(CardType::Artifact), Rest::BottomRandom)?;
    Ok(())
}

/// "Look at the top `N` cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the
/// rest on the bottom of your library in any order." (CR 401.4, 701.20e) as an ability's whole effect (`look_at_top`):
/// `look_for_an_artifact` with the order of the cards put on the bottom the player's choice. Faerie Mechanist (3) and
/// Glint-Nest Crane (4) print it.
pub fn look_for_an_artifact_rest_on_the_bottom_in_any_order<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, N, (0, 1), true, |c| c.is(CardType::Artifact), Rest::BottomChosen)?;
    Ok(())
}

/// Whether `player` may see what an exiled card is (CR 406.3): a face-up one, or a face-down one they were let look at.
pub fn may_look_at_exiled(q: &dyn Query, player: PlayerId, card: ObjectId) -> bool {
    let card = q.obj(card);
    !card.face_down_card() || card.seen_by & (1 << player.0) != 0
}

/// "Look at the top `N` cards of your library. You may reveal a creature card from among them and put it into your hand. Put the
/// rest on the bottom of your library in any order." (CR 401.4, 701.20a) as an ability's whole effect (`look_at_top`): the player
/// chooses the order of the cards put on the bottom, and with no creature card among those looked at all of them go there. A library
/// with fewer cards shows what it has (CR 609.3). Growing Rites of Itlimoc (4) and Commune with Nature (5) print it.
pub fn look_for_a_creature_rest_on_the_bottom_in_any_order<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, N, (0, 1), true, |c| c.is(CardType::Creature), Rest::BottomChosen)?;
    Ok(())
}

/// "Look at the top `COUNT` cards of your library. You may reveal a creature card with power `POWER` or less from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random order." (CR 701.20a, 401.4) as an ability's whole effect
/// (`look_at_top_select`): the power as `select::power_at_most` reads it through `q.chars`, which includes power-defining abilities (CR 604.3). Water Tribe Rallier (4, 3)
/// and Living Phone (5, 2) print it.
pub fn look_for_a_creature_with_power_at_most<const COUNT: usize, const POWER: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_select(g, item.controller, item.object, COUNT, crate::select::creature_cards(crate::select::up_to(1)).with(crate::select::power_at_most(POWER)), true, Rest::BottomRandom)?;
    Ok(())
}

/// `look_at_top` with the cards that may be taken told by a selection rule (`crate::select`: how many, of what quality), asked
/// with `choose::select`: "Look at the top four cards of your library. You may reveal a creature card with mana value 3 or less
/// from among them and put it into your hand. Put the rest on the bottom of your library in a random order." The cards looked at
/// are all shown; the cards the rule allows can be chosen; `reveal` reveals the chosen ones as they go to the hand (CR 701.20a);
/// the others are placed as `rest` says (CR 401.4). With nothing in the library nobody is asked. The cards taken, as they are in
/// the hand. Recruitment Officer, Gavony Dawnguard and There's Coffee in that Nebula print it.
pub fn look_at_top_select(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    rule: Selection,
    reveal: bool,
    rest: Rest,
) -> Result<Vec<ObjectId>, Suspend> {
    look_at_top_select_then(g, player, source, count, rule, reveal, rest, |_, _| Ok(()))
}

/// `look_at_top_select` with a step between the cards going to the hand and the rest being placed: "You may reveal a creature card
/// from among them and put it into your hand. If it's legendary, you gain 3 life. Put the rest on the bottom of your library in a
/// random order" (CR 608.2c). `then` is handed the cards taken, as they are in the hand, and runs whether or not any were; one of the
/// others it moves out of the library is not placed. Ellywick Tumblestrum prints it.
#[allow(clippy::too_many_arguments)]
pub fn look_at_top_select_then(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    rule: Selection,
    reveal: bool,
    rest: Rest,
    then: impl FnOnce(&mut dyn Game, &[ObjectId]) -> Result<(), Suspend>,
) -> Result<Vec<ObjectId>, Suspend> {
    let looked = top_of_library(g, player, count);
    if looked.is_empty() {
        return Ok(Vec::new());
    }
    g.look_at(player, &looked);
    let purpose = if reveal { Purpose::Reveal } else { Purpose::PutIntoHand };
    let chosen = crate::choose::select(g, player, source, purpose, looked.clone(), rule)?;
    let taken = if chosen.is_empty() {
        chosen
    } else if reveal {
        g.reveal(player, &chosen);
        g.return_to_hand_revealed(&chosen)
    } else {
        g.return_to_hand(&chosen)
    };
    then(g, &taken)?;
    match rest {
        Rest::BottomRandom => rest_to_bottom_in_random_order(g, player, &looked),
        Rest::BottomChosen => {
            let left: Vec<ObjectId> = looked.iter().copied().filter(|&c| is_live(g, c) && g.obj(c).zone == Zone::library(player)).collect();
            let order = ask_library_order(g, player, source, &left, DestinationKind::LibraryBottom)?;
            g.arrange_library(player, &[], &order);
        }
    }
    Ok(taken)
}

/// "Reveal the top `count` cards of your library. Put any cards the rule allows from among them into your hand. Put the rest on the
/// bottom of your library in a random order." (CR 701.20a, 401.4, 608.2d): every card revealed is shown (`g.reveal`, moving
/// nothing) and the player chooses from them with `choose::select`, `rule` saying how many and of what quality and together how.
/// A library with fewer cards reveals what it has (CR 609.3); with nothing in it, or none of them one the rule allows, nobody is
/// asked. The cards taken, as they are in the hand. Rip, Spawn Hunter prints it with "creature and/or Vehicle cards with different
/// powers", Torsten, Founder of Benalia with "creature and/or land cards".
pub fn reveal_top_select_to_hand_rest_to_bottom_in_random_order(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize, rule: Selection) -> Result<Vec<ObjectId>, Suspend> {
    let revealed = top_of_library(g, player, count);
    if revealed.is_empty() {
        return Ok(Vec::new());
    }
    g.reveal(player, &revealed);
    let any = cantrip_api::select::first_answer(&*g, &rule, player, source, &revealed, true).is_some_and(|taken| !taken.is_empty());
    let chosen = if any { crate::choose::select(g, player, source, Purpose::PutIntoHand, revealed.clone(), rule)? } else { Vec::new() };
    let taken = if chosen.is_empty() { chosen } else { g.return_to_hand_revealed(&chosen) };
    rest_to_bottom_in_random_order(g, player, &revealed);
    Ok(taken)
}

/// "If it's a land card, you may put it onto the battlefield [tapped]" (CR 608.2d, 305.1) for a card just revealed as the ability
/// resolves: asked only of a land card, which every player can see it is, and the permanent arrives under its owner's control,
/// `tapped` or not. Whether it entered - not whether the player said yes, so one a replacement effect stops (CR 614.6) did not.
/// Commander Spock (tapped) prints it; a card only looked at is `look_at_top_may_put_land_onto_battlefield`'s.
pub fn may_put_land_onto_battlefield(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    card: ObjectId,
    tapped: bool,
) -> Result<bool, Suspend> {
    let owner = g.obj(card).owner;
    if !g.chars(card).is(CardType::Land) || !crate::effects::ask_may_enter(g, player, source, &[(card, owner)], Purpose::Optional)? {
        return Ok(false);
    }
    put_land_onto_battlefield(g, card, tapped)
}

/// `card`, a land card, onto the battlefield under its owner's control, `tapped` or not: whether it entered.
fn put_land_onto_battlefield(g: &mut dyn Game, card: ObjectId, tapped: bool) -> Result<bool, Suspend> {
    let arrived = g.put_onto_battlefield(card, g.obj(card).owner, tapped)?;
    Ok(g.is_on_battlefield(arrived))
}

/// "Look at the top card of your library. If it's a land card, you may put it onto the battlefield [tapped]." (CR 701.20a,
/// 608.2c): the card is looked at whatever it is, and the player asked whatever it is too, since asking only of a land would
/// tell the other seats it is one (CR 400.2): a yes to a nonland card leaves it where it is. The card looked at, as it was in the
/// library, `None` when the library is empty and nothing is looked at; one that was not put anywhere is still there. Mobile
/// Homestead prints it as it is; `look_at_top_land_onto_battlefield_else_hand` adds the card going to the hand.
pub fn look_at_top_may_put_land_onto_battlefield(g: &mut dyn Game, item: &StackItem, tapped: bool) -> Result<Option<ObjectId>, Suspend> {
    look_at_top_may_put_onto_battlefield(g, item, |c| c.is(CardType::Land), Purpose::Optional, tapped)
}

/// `look_at_top_may_put_land_onto_battlefield` for a card `wanted` says qualifies, asked as `purpose`. The card looked at is handed back
/// whether or not it was put there. Kenessos, Priest of Thassa prints it of four creature types.
pub fn look_at_top_may_put_onto_battlefield(g: &mut dyn Game, item: &StackItem, wanted: impl Fn(&Chars) -> bool, purpose: Purpose, tapped: bool) -> Result<Option<ObjectId>, Suspend> {
    let looked = top_of_library(g, item.controller, 1);
    g.look_at(item.controller, &looked);
    g.end_sentence();
    let Some(&top) = looked.first() else { return Ok(None) };
    if crate::effects::ask_may(g, item.controller, item.object, purpose)? && wanted(&g.chars(top)) {
        g.put_onto_battlefield(top, item.controller, tapped)?;
    }
    g.end_sentence();
    Ok(Some(top))
}

/// "Look at the top card of your library. If it's a [`wanted`] card, you may put it onto the battlefield [tapped]. If you don't put
/// the card onto the battlefield, put it into your hand." (CR 701.20a, 608.2c): the card is looked at whatever it is, and the player
/// asked as `purpose` whatever it is (`look_at_top_may_put_land_onto_battlefield`). "If you don't" asks what the player chose, not
/// what then happened (CR 118.12): a card they chose to put there that a replacement effect sent elsewhere stays where it went. So
/// only a card still in the library goes to the hand: one of another type, one the player declined, and one that can't enter
/// (Grafdigger's Cage), which nobody put anywhere. An empty library does nothing. Believe (Reason // Believe) prints it of a
/// creature card, N'Yami-Class Mother Ship of a permanent card, and `look_at_top_land_onto_battlefield_else_hand`'s cards of a land.
pub fn look_at_top_onto_battlefield_else_hand(g: &mut dyn Game, item: &StackItem, wanted: impl Fn(&Chars) -> bool, purpose: Purpose, tapped: bool) -> Result<(), Suspend> {
    if let Some(top) = look_at_top_may_put_onto_battlefield(g, item, wanted, purpose, tapped)? {
        // A card that left the library is a new object, which this does not name (CR 400.7).
        g.return_to_hand(&[top]);
    }
    Ok(())
}

/// `look_at_top_onto_battlefield_else_hand` of a land card. Risen Reef and Fecund Greenshell (tapped) and Wickerfolk Thresher
/// (untapped) print it.
pub fn look_at_top_land_onto_battlefield_else_hand(g: &mut dyn Game, item: &StackItem, tapped: bool) -> Result<(), Suspend> {
    look_at_top_onto_battlefield_else_hand(g, item, |c| c.is(CardType::Land), Purpose::Optional, tapped)
}

/// "Look at the top `count` cards of your library. Put up to `most` [`kind`] cards [with total mana value N or less]
/// from among them onto the battlefield. Put the rest on the bottom of your library in a random order [or
/// `Rest::BottomChosen`: "in any order"]." (CR 401.2, 401.4): the player sees every card looked at (a smaller library
/// shows what it has, CR 609.3) and chooses among those `wanted` says qualify, read where they are (an {X} in the
/// library is 0, CR 202.3e); with `total`, the cards chosen together have mana values adding up to at most it
/// (`choose::cards_within_total`), without it each card is judged alone. The cards chosen enter the battlefield at
/// once, under the player's control (CR 110.2a), `tapped` or not, and the others still in the library go to the bottom, as `rest` says.
/// With nothing qualifying nobody is asked. The permanents that arrived are returned. Aang, at the Crossroads ("you may
/// put a creature card with mana value 4 or less", one), United Battlefront and Storm the Festival (up to two), and
/// Michelangelo's Technique (up to two, total mana value 6 or less) print it with a random order, untapped; Kaslem's
/// Stonetree, Silverback Elder, Elvish Rejuvenator, Ignis Scientia and Freestrider Lookout (one land card, `tapped`) too; Collected Company (up
/// to two) and Mayael the Anima (one) with the player's.
pub fn look_at_top_onto_battlefield(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    most: u8,
    kind: &'static str,
    wanted: impl Fn(&dyn Query, ObjectId) -> bool,
    total: Option<u32>,
    tapped: bool,
    rest: Rest,
) -> Result<Vec<ObjectId>, Suspend> {
    look_at_top_onto_battlefield_then(g, player, source, count, most, kind, wanted, total, tapped, rest, |_, _| Ok(()))
}

/// `look_at_top_onto_battlefield` with a step between the cards entering and the rest going to the bottom: "Put a Hero,
/// Equipment, or Vehicle card from among them onto the battlefield. If it's a double-faced card, you may transform it. Put the
/// rest on the bottom of your library in a random order" (CR 608.2c). `then` is handed the permanents that arrived and runs
/// before the rest are placed. Nick Fury, Agent of S.H.I.E.L.D. prints it.
pub fn look_at_top_onto_battlefield_then(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    most: u8,
    kind: &'static str,
    wanted: impl Fn(&dyn Query, ObjectId) -> bool,
    total: Option<u32>,
    tapped: bool,
    rest: Rest,
    then: impl FnOnce(&mut dyn Game, &[ObjectId]) -> Result<(), Suspend>,
) -> Result<Vec<ObjectId>, Suspend> {
    let looked = top_of_library(g, player, count);
    if looked.is_empty() {
        return Ok(Vec::new());
    }
    g.look_at(player, &looked);
    let permitted: Vec<ObjectId> = looked.iter().copied().filter(|&c| wanted(g, c)).collect();
    let chosen = match total {
        Some(total) => crate::choose::cards_within_total(g, player, source, Purpose::PutOntoBattlefield, kind, looked.clone(), permitted, u32::from(most), total)?,
        None => crate::choose::cards_from_kind(g, player, source, Purpose::PutOntoBattlefield, kind, looked.clone(), permitted, u32::from(most), true)?,
    };
    let arrived = enter_and_place(g, player, source, &looked, chosen, tapped, rest, then)?;
    Ok(arrived)
}

/// `look_at_top_onto_battlefield` with the cards that may be put onto the battlefield told by a selection rule
/// (`crate::select`: how many, of what quality, together how), asked with `choose::select`: "Look at the top seven cards of
/// your library. Put up to X artifact and/or creature cards with mana value 3 or less from among them onto the battlefield.
/// Put the rest on the bottom of your library in a random order." The cards looked at are all shown, those the rule allows
/// chosen, and the chosen enter together under the player's control (CR 110.2a), `tapped` or not; the rest are placed as
/// `rest` says (CR 608.2c). With nothing in the library nobody is asked. The permanents that arrived are returned. Kayla's
/// Reconstruction prints it; the cards that name their cards by closure (`look_at_top_onto_battlefield`) print the same sequence.
pub fn look_at_top_onto_battlefield_select(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    rule: Selection,
    tapped: bool,
    rest: Rest,
) -> Result<Vec<ObjectId>, Suspend> {
    let looked = top_of_library(g, player, count);
    if looked.is_empty() {
        return Ok(Vec::new());
    }
    g.look_at(player, &looked);
    let chosen = crate::choose::select(g, player, source, Purpose::PutOntoBattlefield, looked.clone(), rule)?;
    enter_and_place(g, player, source, &looked, chosen, tapped, rest, |_, _| Ok(()))
}

/// The chosen cards enter together (CR 110.2a), `then` runs, and the rest of the cards looked at are placed as `rest` says.
fn enter_and_place(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    looked: &[ObjectId],
    chosen: Vec<ObjectId>,
    tapped: bool,
    rest: Rest,
    then: impl FnOnce(&mut dyn Game, &[ObjectId]) -> Result<(), Suspend>,
) -> Result<Vec<ObjectId>, Suspend> {
    let arrived = if chosen.is_empty() {
        Vec::new()
    } else {
        let entering: Vec<_> = chosen.into_iter().map(|c| (c, player, tapped, player)).collect();
        g.put_all_onto_battlefield_by(&entering, &[])?
    };
    then(g, &arrived)?;
    match rest {
        Rest::BottomRandom => rest_to_bottom_in_random_order(g, player, looked),
        Rest::BottomChosen => {
            let left: Vec<ObjectId> = looked.iter().copied().filter(|&c| is_live(g, c) && g.obj(c).zone == Zone::library(player)).collect();
            let order = ask_library_order(g, player, source, &left, DestinationKind::LibraryBottom)?;
            g.arrange_library(player, &[], &order);
        }
    }
    Ok(arrived)
}

/// The Eclipsed scouts' enters ability: "look at the top four cards of your library. You may reveal a [`creature`] card, or a
/// [`land_a`] or [`land_b`] card, from among them and put it into your hand. Put the rest on the bottom of your library in a
/// random order." The three types are read through the source's words (CR 612): a creature type and two basic land types are
/// all text a text-changing effect can change. Eclipsed Boggart (Goblin, Swamp, Mountain), Eclipsed Elf (Elf, Swamp, Forest),
/// Eclipsed Flamekin (Elemental, Island, Mountain), Eclipsed Kithkin (Kithkin, Forest, Plains) and Eclipsed Merrow (Merfolk,
/// Plains, Island) print it.
pub fn look_for_type_or_two_basic_land_types(g: &mut dyn Game, item: &StackItem, creature: Subtype, land_a: Subtype, land_b: Subtype) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (creature, land_a, land_b) = (words.subtype(creature), words.subtype(land_a), words.subtype(land_b));
    look_at_top(g, item.controller, item.object, 4, (0, 1), true, |c| c.has_subtype(creature) || c.has_subtype(land_a) || c.has_subtype(land_b), Rest::BottomRandom)?;
    Ok(())
}

/// "Put the rest on the bottom of your library in a random order" (CR 401.4) after looking at `looked`, cards of `player`'s
/// library: those still in it, a card taken having left. Narset, Parter of Veils, Once Upon a Time and United Battlefront print it.
/// "Put the rest on the bottom of their library in a random order" (CR 401.4, 701.57a): the cards an exiling walk exiled
/// that are still in exile - the card it stopped on has been cast, put into a hand or assimilated - go to the bottom of
/// their owner's library, shuffled among themselves. Discover, The Borg Queen and Sanwell, Avenger Ace print it, the first as "the other
/// exiled cards go to the bottom of the library in a random order".
pub fn rest_of_exiled_to_bottom_in_random_order(g: &mut dyn Game, exiled: &[ObjectId]) {
    let rest: Vec<ObjectId> = exiled.iter().copied().filter(|&c| is_live(g, c) && g.obj(c).zone.is(ZoneKind::Exile)).collect();
    g.put_into_library(&rest, LibraryPlace::BottomInRandomOrder);
}

/// "Each player mills `count` cards" (CR 701.17a, 101.4): every player in the game mills together, as one instruction, and a
/// player with fewer cards mills what they have (CR 701.17b). The cards milled, of every player, as they are where they went
/// (`MillResult`): those in a public zone (CR 701.17c) for "from among the milled cards" and "put into a graveyard this way" (Dread
/// Summons, X; Gyruda, Doom of Depths, four), every one for "if a land card was milled this way" (Locke, Treasure Hunter, one).
/// `effects::each_player_mills` is the sentence alone.
pub fn each_player_mills(g: &mut dyn Game, count: u32) -> MillResult {
    let mills: Vec<(PlayerId, u32)> = g.state().apnap().map(|p| (p, count)).collect();
    g.mill_together(&mills)
}

/// "[Each of `players`] reveals cards from the top of their library until they reveal a land card, then puts those cards into
/// their graveyard" (CR 701.20a, 101.4, 400.3): the land goes with the cards above it, and the cards of all the players go
/// together. A library with no land in it is revealed, and put into the graveyard, whole. Consuming Aberration (each
/// opponent) and Balustrade Spy (target player) print it.
pub fn reveal_until_a_land_into_graveyard(g: &mut dyn Game, players: &[PlayerId]) {
    let mut revealed: Vec<ObjectId> = Vec::new();
    for &player in players {
        let (found, rest) = reveal_until_n(g, player, 1, &|q, card| q.chars(card).is(CardType::Land));
        revealed.extend(rest);
        revealed.extend(found);
    }
    g.put_into_graveyard(&revealed);
}

/// "Mill `n` cards, then put [cards] from among them into your hand" (CR 701.17a, 608.2d): the cards the mill moved are the ones
/// offered, as they are where they went (a graveyard, or another public zone by a replacement effect, CR 701.17c); those `rule` allows, as many as its
/// count says (an "up to one" for a "you may"), and nothing is asked when nothing was milled. Thranduil, Sindarin Liege (up to
/// two land cards), Transwarp Hub (up to two artifact cards), Rickety Gazebo (up to two permanent cards), Smuggler's Surprise (up
/// to two creature and/or land cards) and Rosheen, Roaring Prophet (a card with {X} in its mana cost) print it.
pub fn mill_then_select_to_hand(g: &mut dyn Game, item: &StackItem, n: u32, rule: Selection) -> Result<(), Suspend> {
    let you = item.controller;
    let milled = g.mill(you, n);
    g.end_sentence();
    let chosen = crate::choose::select(g, you, item.object, Purpose::PutIntoHand, milled, rule)?;
    g.return_to_hand(&chosen);
    Ok(())
}

pub fn rest_to_bottom_in_random_order(g: &mut dyn Game, player: PlayerId, looked: &[ObjectId]) {
    let rest: Vec<ObjectId> = looked.iter().copied().filter(|c| is_live(g, *c) && g.obj(*c).zone == Zone::library(player)).collect();
    g.bottom_in_random_order(player, &rest);
}

/// "Look at that many cards from the top of your library. [You may exile / Exile up to one] nonland card from among them and put the
/// rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost" (CR 401.4, 608.2c,
/// 608.2g, 118.9). "That many" is the damage the trigger carried from the event (`matched_damage_amount`), so it does not change
/// afterwards; a library with fewer cards shows what it has (CR 609.3). A land card is no choice for the exile, and with no nonland
/// card among them the cards are still looked at and all go to the bottom. Only a card that really arrived in exile (a replacement
/// effect could have sent it elsewhere) is the exiled card. The Key to the Vault and Duelist's Flame print it.
pub fn look_at_that_many_exile_a_nonland_and_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, item.matched_damage_amount() as usize);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let nonland: Vec<ObjectId> = looked.iter().copied().filter(|&c| !g.chars(c).is(CardType::Land)).collect();
    let most = nonland.len().min(1) as u32;
    let ask = RequestKind::DistributeCards {
        source: item.object,
        cards: looked.clone(),
        destinations: vec![
            Destination { kind: DestinationKind::Exile, min: 0, max: most, eligible: nonland },
            Destination { kind: DestinationKind::LibraryBottom, min: 0, max: u32::MAX, eligible: looked.clone() },
        ],
        may_shuffle: false,
    };
    let Answer::Placements { placements, .. } = g.ask(you, ask)? else { return Ok(()) };
    let chosen = placements.first().and_then(|p| p.first().copied());
    let exiled = chosen.map(|card| g.exile(card)).filter(|&card| g.obj(card).zone.is(ZoneKind::Exile));
    rest_to_bottom_in_random_order(g, you, &looked);
    if let Some(card) = exiled {
        crate::choose::may_cast_free_card(g, you, item.object, card, u32::MAX, Purpose::CastFree)?;
    }
    Ok(())
}

/// "Look at the top `N` cards of your library. You may cast a spell from among them without paying its mana cost. Put the rest on the
/// bottom of your library in a random order." (CR 608.2g, 118.9). A land is no spell, and a spell with X in its cost has X as zero
/// (CR 107.3b). The rest go to the bottom once that spell is on the stack, so before it resolves (the ruling on Svella). Svella, Ice
/// Shaper (four) and Aetherworks Marvel (six) print it.
pub fn look_at_top_cast_one_free_rest_to_bottom<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = crate::top_of_library(g, you, N);
    g.look_at(you, &looked);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    crate::choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &looked, 1, terms, |_, _, _| true)?;
    rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

/// "Reveal cards from the top of your library until you reveal a card that `qualifies`. Put that card into your hand and the
/// rest on the bottom of your library in a random order" (CR 701.20, 401.4). A library holding no such card is revealed
/// whole and put back in a random order. Spinner of Souls (a creature card), Page, Loose Leaf (an instant or sorcery card)
/// and Heirloom Blade (a creature card sharing a type with the creature) print it.
pub fn reveal_until_to_hand_rest_to_bottom(g: &mut dyn Game, player: PlayerId, qualifies: &dyn Fn(&dyn Query, ObjectId) -> bool) {
    let (found, rest) = reveal_until(g, player, qualifies);
    if let Some(card) = found {
        g.return_to_hand_revealed(&[card]);
    }
    rest_to_bottom_in_random_order(g, player, &rest);
}

/// "Reveal the top `count` cards of your library. Put a land card from among them onto the battlefield [tapped] and the
/// rest into your graveyard" (CR 701.20, 404.3): `reveal_top_select_onto_battlefield_rest_to_graveyard` for exactly one land
/// card, which must be chosen whenever one is revealed. Cavalier of Thorns prints it untapped; Hit It! prints it tapped.
pub fn reveal_top_land_to_battlefield_rest_to_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    tapped: bool,
) -> Result<(), Suspend> {
    reveal_top_select_onto_battlefield_rest_to_graveyard(g, player, source, count, crate::select::land_cards(crate::select::as_many_as_can(1)), tapped)?;
    Ok(())
}

/// "Reveal the top `count` cards of your library. Put the cards `rule` allows from among them onto the battlefield and the
/// rest into your graveyard" (CR 701.20, 400.3): revealing moves nothing; the chosen cards enter together (CR 110.2a), and
/// every revealed card that was not put onto the battlefield goes to the graveyard together, in the order their owner
/// chooses (CR 404.3) - a chosen card that could not enter (an Aura with nothing to enchant stays where it is, CR 303.4g)
/// included. An empty library does nothing and a short one reveals what it has (CR 609.3). The permanents that arrived are
/// returned. Cavalier of Thorns and Hit It! put one land card; Genesis Wave puts any number of permanent cards.
pub fn reveal_top_select_onto_battlefield_rest_to_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    rule: Selection,
    tapped: bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let revealed = top_of_library(g, player, count);
    if revealed.is_empty() {
        return Ok(Vec::new());
    }
    g.reveal(player, &revealed);
    let chosen = crate::choose::select(g, player, source, Purpose::PutOntoBattlefield, revealed.clone(), rule)?;
    let arrived = if chosen.is_empty() {
        Vec::new()
    } else {
        let entering: Vec<_> = chosen.into_iter().map(|c| (c, player, tapped, player)).collect();
        g.put_all_onto_battlefield_by(&entering, &[])?
    };
    // What entered is no longer the object revealed (CR 400.7), so it is not moved; what did not enter is.
    g.put_into_graveyard(&revealed);
    Ok(arrived)
}

/// "Reveal the top `count` cards of your library. You may put a card that passes `wanted` from among them into your hand.
/// Put the rest into your graveyard" (CR 701.20, 400.3): the rest go together, in the order their owner arranges them (CR
/// 404.3, asked by the core). With nothing to take
/// nobody is asked. Satyr Wayfinder (a land card) and Malevolent Rumble (a permanent card) print it.
pub fn reveal_top_take_one_rest_to_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    wanted: fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    top_take_one_rest_to_graveyard(g, player, source, count, true, (0, 1), wanted)?;
    Ok(())
}

/// "Reveal the top `count` cards of your library. You may put any number of `wanted` cards from among them into your hand. Put the
/// rest into your graveyard" (CR 701.20a, 404.3): `reveal_top_take_one_rest_to_graveyard` for up to `most` of the cards, `u32::MAX`
/// for "any number" (CR 609.3 for a short library, which shows what it has). Nothing wanted asks nobody. Glacial Revelation (six,
/// any number of snow permanent cards) and Kruphix's Insight (six, up to three enchantment cards) print it.
pub fn reveal_top_take_any_rest_to_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    most: u32,
    wanted: fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    top_take_one_rest_to_graveyard(g, player, source, count, true, (0, most), wanted)?;
    Ok(())
}

/// "Look at the top two cards of your library. Put one of them into your hand and the other on the bottom of your library"
/// (CR 401.2, 401.4): `look_at_top` for exactly one card, taken whatever it is, the other placed on the bottom; a library of
/// one card puts it into the hand and one of none does nothing (CR 609.3). Sleight of Hand and Stress Dream print it.
pub fn look_at_top_two_take_one_other_on_bottom(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    look_at_top(g, player, source, 2, (1, 1), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

/// "Look at the top two cards of your library. Put one of them into your graveyard." (CR 701.20e, 608.2d): one must go, and the
/// other was never moved, so it is still on top of the library (the cards' rulings). A library of one card shows that card, and it is
/// the one put into the graveyard (CR 609.3). Celestus Sanctifier and Jace, the Living Guildpact print it.
pub fn look_at_top_two_put_one_into_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let looked = top_of_library(g, item.controller, 2);
    g.look_at(item.controller, &looked);
    g.end_sentence();
    let rule = crate::select::cards(crate::select::as_many_as_can(1));
    let binned = crate::choose::select(g, item.controller, item.object, Purpose::PutIntoGraveyard, looked, rule)?;
    g.put_into_graveyard(&binned);
    Ok(())
}

/// "{1}: Look at the top card of your library." (CR 701.20e): the card is looked at, not revealed, and stays on top. An ability
/// effect for `CardDef`, the way `look_at_target_players_top` is for a target player. Four Deceivers print it.
pub fn look_at_your_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 1);
    g.look_at(item.controller, &top);
    Ok(())
}

/// "Look at the top `N` cards of target player's library" (CR 701.20e, 608.2b): the cards are looked at, not revealed, and stay
/// where they are. Rootwater Mystic (one) and Orcish Spy (three) print it. No target, no look.
pub fn look_at_target_players_top<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let cards = top_of_library(g, player, N);
    g.look_at(item.controller, &cards);
    Ok(())
}

/// "{2}: Reveal the top card of your library. If it's a land card, this creature gets +`power`/+`toughness` and gains `keyword`
/// until end of turn. Activate only once each turn." (CR 701.20a, 611.2a): revealing moves nothing, so the card stays on top.
/// Brutal, Callous and Feral Deceiver print it.
pub fn reveal_top_card_pump_and_gain_if_land(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keyword: Keyword) -> Result<(), Suspend> {
    let top = top_of_library(g, item.controller, 1);
    g.reveal(item.controller, &top);
    if top.first().is_some_and(|&card| g.chars(card).is(CardType::Land)) {
        instruction(g, |g| {
            crate::pump(g, item.object, item.object, power, toughness);
            crate::effects::gain_until_end_of_turn(g, item.object, item.object, keyword);
        });
    }
    Ok(())
}

/// "Reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand."
/// (CR 701.20a, 608.2c): a land card enters untapped under the ability's controller's control, and one that can't enter stays on
/// top of the library, since "otherwise" is about a card that is no land. An empty library does nothing. Skyward Eye Prophets and
/// Nadu, Winged Wisdom print it.
pub fn reveal_top_land_onto_battlefield_else_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    if g.chars(top).is(CardType::Land) {
        g.put_onto_battlefield(top, you, false)?;
    } else {
        g.return_to_hand_revealed(&[top]);
    }
    Ok(())
}

/// "You may reveal the top card of your library" (CR 608.2d, 701.20a): the ability's controller is asked `question` as it resolves,
/// whatever the card is, and the card is revealed and returned if they say yes: "if a [quality] card is revealed this way" is then the
/// ability's to judge. Revealing moves nothing, so the card stays on top. An empty library has nothing to reveal and asks nothing.
/// Galadriel of Lothlórien, Isolated Watchtower, Elven Farsight, Urza Assembles the Titans and Vesuvan Drifter print it.
pub fn may_reveal_top_card(g: &mut dyn Game, item: &StackItem, question: &'static Question) -> Result<Option<ObjectId>, Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(None) };
    if !crate::effects::ask_may(g, you, item.object, Purpose::Ask(question))? {
        return Ok(None);
    }
    g.reveal(you, &[top]);
    Ok(Some(top))
}

/// "Look at the top `count` cards of [`owner`'s] library, then put them back in any order." (CR 701.20e, 401.4): `looker` alone
/// sees the cards and orders them. A smaller library shows what it has (CR 609.3), and fewer than two cards ask nothing.
/// Gilt-Leaf Seer (two), Descendant of Soramaro (as many as the cards in your hand) and Elemental Augury (three, target player's)
/// print it.
pub fn look_at_top_put_back_in_any_order(g: &mut dyn Game, looker: PlayerId, owner: PlayerId, source: ObjectId, count: usize) -> Result<(), Suspend> {
    let looked = top_of_library(g, owner, count);
    g.look_at(looker, &looked);
    let order = ask_library_order(g, looker, source, &looked, DestinationKind::LibraryTop)?;
    g.arrange_library(owner, &order, &[]);
    Ok(())
}

/// "Look at the top `count` cards of your library. Put one of those cards into your hand and the rest into your graveyard"
/// (CR 701.20e, 400.3): the card is not revealed and taking it is not optional, so a library with any card shows the player
/// what it has and one is taken (CR 609.3 for a short library); the rest go together, in the order their owner arranges them
/// (CR 404.3). Stirring Honormancer prints it, as do Forbidden Alchemy, Glimpse the Future and Professor Onyx.
pub fn look_at_top_take_one_rest_to_graveyard(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize) -> Result<(), Suspend> {
    top_take_one_rest_to_graveyard(g, player, source, count, false, (1, 1), |_| true)?;
    Ok(())
}

/// "Look at the top `count` cards of your library. Put `take` of them into your hand and the rest into your graveyard"
/// (CR 701.20e, 400.3): `look_at_top_take_one_rest_to_graveyard` for several cards, none optional, so a library holding
/// `take` cards or more shows the player what it has and exactly `take` are taken (a shorter one gives all it has, CR 609.3);
/// the rest go together, in the order their owner arranges them (CR 404.3). Rakshasa's Bargain (two of four) and Underrealm
/// Lich (one of three, in place of a draw) print it.
pub fn look_at_top_take_some_rest_to_graveyard(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize, take: u32) -> Result<(), Suspend> {
    top_take_one_rest_to_graveyard(g, player, source, count, false, (take, take), |_| true)?;
    Ok(())
}

/// "Look at the top `N` cards of your library. Put up to `BACK` of them back on top of your library in any order and the rest into
/// your graveyard." (CR 701.20, 401.4, 404.3) as an ability's whole effect: a library of fewer than `N` shows what it has (CR 609.3)
/// and one of none does nothing. The rest go to the graveyard together, in the order their owner arranges them; the cards kept go back
/// on top in the order the player chooses, the first highest (CR 401.4). "You may put one of those cards back" is `BACK` of 1: Gurmag
/// Nightwatch, Gutless Plunderer and Sage of Days (3 looked at) print it. Rowan's Grim Search is 4 and 2.
pub fn look_at_top_put_up_to_back_rest_to_graveyard<const N: usize, const BACK: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_put_up_to_back(g, item, N, BACK, DestinationKind::Graveyard)
}

/// "Look at the top `N` cards of your library. You may put [up to `BACK`] of those cards back on top of your library. Exile the
/// rest." (CR 701.20, 701.13a) as an ability's whole effect: `look_at_top_put_up_to_back_rest_to_graveyard` with the rest exiled
/// together, face up. Devourer of Destiny (4 and 1) prints it.
pub fn look_at_top_put_up_to_back_rest_exiled<const N: usize, const BACK: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top_put_up_to_back(g, item, N, BACK, DestinationKind::Exile)
}

fn look_at_top_put_up_to_back(g: &mut dyn Game, item: &StackItem, count: usize, back: u32, rest_to: DestinationKind) -> Result<(), Suspend> {
    let player = item.controller;
    let looked = top_of_library(g, player, count);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(player, &looked);
    let ask = RequestKind::DistributeCards {
        source: item.object,
        cards: looked.clone(),
        destinations: vec![
            Destination { kind: DestinationKind::LibraryTop, min: 0, max: back, eligible: looked.clone() },
            Destination { kind: rest_to, min: 0, max: u32::MAX, eligible: looked.clone() },
        ],
        may_shuffle: false,
    };
    let mut kept = Vec::new();
    if let Answer::Placements { placements, .. } = g.ask(player, ask)? {
        kept = placements[0].clone();
    }
    let rest: Vec<ObjectId> = looked.into_iter().filter(|c| !kept.contains(c)).collect();
    if rest_to == DestinationKind::Exile {
        g.exile_all(&rest);
    } else {
        g.put_into_graveyard(&rest);
    }
    g.arrange_library(player, &kept, &[]);
    Ok(())
}

/// "Reveal the top `count` cards of your library. Put a [wanted] card from among them into your hand and the rest into your
/// graveyard" (CR 701.20a, 404.3), or, not `reveal`, the same of cards looked at: between `min` and `max` of the cards that pass
/// `wanted` are taken, fewer when fewer pass (CR 609.3). The wrappers above fix the shapes several cards print; Tracker's
/// Instincts reveals four and must take a creature card if there is one. The cards taken that arrived in the hand, as they are
/// there (a replacement may send one elsewhere), for a "for each card you put into your hand this way" (Search for Blex).
pub fn top_take_one_rest_to_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    reveal: bool,
    (min, max): (u32, u32),
    wanted: fn(&Chars) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let revealed = top_of_library(g, player, count);
    if revealed.is_empty() {
        return Ok(Vec::new());
    }
    if reveal {
        g.reveal(player, &revealed);
    } else {
        g.look_at(player, &revealed);
    }
    let takeable: Vec<ObjectId> = revealed.iter().copied().filter(|&c| wanted(&g.chars(c))).collect();
    // A short library gives all it has (CR 609.3).
    let (min, max) = (min.min(takeable.len() as u32), max.min(takeable.len() as u32));
    let mut taken = Vec::new();
    if !takeable.is_empty() {
        let ask = RequestKind::DistributeCards {
            source,
            cards: revealed.clone(),
            destinations: vec![
                Destination { kind: DestinationKind::Hand, min, max, eligible: takeable },
                Destination { kind: DestinationKind::Graveyard, min: 0, max: u32::MAX, eligible: revealed.clone() },
            ],
            may_shuffle: false,
        };
        if let Answer::Placements { placements, .. } = g.ask(player, ask)? {
            taken = placements[0].clone();
        }
    }
    let arrived = if reveal { g.return_to_hand_revealed(&taken) } else { g.return_to_hand(&taken) };
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|c| !taken.contains(c)).collect();
    g.put_into_graveyard(&rest);
    Ok(arrived)
}

/// "If two cards that share [a quality] were milled this way" (CR 608.2c): whether any two of `milled`, every card milled
/// (`MillResult::milled`), are such a pair, `share` judging two of them where they went (a graveyard, or another zone by a
/// replacement effect). It is asked of every card milled, however many that is and not the two the text says to mill: a replacement effect
/// may have made it more (CR 614.1a: The Water Crystal), and a short library fewer (CR 701.17b), one or none being no two
/// cards. Grindstone (a color) and The Tale of Tamiyo (a card type) print it.
pub fn two_milled_cards_share(milled: &[ObjectId], share: impl Fn(ObjectId, ObjectId) -> bool) -> bool {
    milled.iter().enumerate().any(|(i, &card)| milled[i + 1..].iter().any(|&other| share(card, other)))
}

/// "Any number of target players each mill `cards` cards" (CR 701.17, 101.4): every target still legal mills `cards` at once, one
/// simultaneous mill (`Game::mill_together`). Riverchurn Monument's "{1}, {T}" ability mills two; Court of Cunning's upkeep ability
/// mills two, or ten while its controller is the monarch, the count read as it resolves.
pub fn each_target_player_mills(g: &mut dyn Game, item: &StackItem, cards: u32) -> Result<(), Suspend> {
    let mills: Vec<(PlayerId, u32)> = crate::targets::legal_players(g, item).into_iter().map(|p| (p, cards)).collect();
    g.mill_together(&mills);
    Ok(())
}

/// "Mill `count` cards. You may put a [`kind`] card from among them into your hand" (CR 701.17, 701.17c): the cards milled
/// are the ones it may take from, as they are where they went (a graveyard, or another public zone by a replacement effect); `wanted`
/// says which of them qualify, `kind` is how the question words it. Nobody is asked when none qualifies, and choosing none
/// declines. The card chosen is returned, as it was before it moved: a following "if you don't" asks only whether the player chose
/// to, wherever a replacement then sent the card (CR 118.12; a commander to the command zone, CR 903.9b). What a text that names the
/// hand asks of it is asked of what it became. Six and Town Greeter (a land), Tetzin, Gnome Champion (an artifact), Eerie Gravestone and Barrowgoyf
/// (a creature, the latter after its own "you may mill"), Dredger's Insight (an artifact, creature, or land) and Rick Jones, Destined
/// Sidekick (a Hero or enchantment, `wanted` capturing the Hero word of its text, CR 612) and Midnight Tilling (a permanent) print it.
pub fn mill_then_may_take_into_hand(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: u32,
    kind: &'static str,
    wanted: impl Fn(&Chars) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let milled = g.mill(player, count);
    let takeable: Vec<ObjectId> = milled.iter().copied().filter(|&c| wanted(&g.chars(c))).collect();
    let chosen = crate::choose::cards_from_kind(g, player, source, Purpose::PutIntoHand, kind, milled, takeable, 1, true)?;
    g.return_to_hand(&chosen);
    Ok(chosen)
}

/// "Mill `count` cards. You may put a land card from among them into your hand. If you don't, put a +1/+1 counter on this
/// creature" (CR 701.17, 608.2c, 118.12): declining, or no land among the milled cards, is not doing so and gives the
/// counter, on the ability's source (nothing if it has left the battlefield, CR 400.7). Ainok Wayfarer and Ostrich-Horse print it.
pub fn mill_then_may_take_land_or_grow(g: &mut dyn Game, item: &StackItem, count: u32) -> Result<(), Suspend> {
    let taken = mill_then_may_take_into_hand(g, item.controller, item.object, count, "land", |c| c.is(CardType::Land))?;
    if taken.is_empty() {
        g.add_counters(item.object, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// "Mill `count` cards. Then put a [`wanted`] card from among the milled cards onto the battlefield" (CR 701.17, 701.17c): the
/// card is not optional, one is chosen whenever any milled card qualifies, and the milled cards are found where they went (a
/// graveyard, or another public zone by a replacement effect). An Aura chooses what it enchants as it enters (CR 303.4f). Fetch Quest
/// (a creature, enchantment, or land) and Bind to Life (a creature) print it.
pub fn mill_then_put_onto_battlefield(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: u32,
    wanted: fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    let among = g.mill(player, count);
    let eligible: Vec<ObjectId> = among.iter().copied().filter(|&c| wanted(&g.chars(c))).collect();
    if let Some(card) = crate::choose::card_from(g, player, source, Purpose::PutOntoBattlefield, among, eligible)? {
        g.put_onto_battlefield_by(card, player, false, player)?;
    }
    Ok(())
}

/// "Mill `count` cards. When you do, [`reflexive`]" (CR 701.17, 603.12): the reflexive ability triggers when the controller
/// carried out the mill in full - as many cards milled as the instruction said once replacement effects changed it. With
/// fewer cards in the library they mill what they can and nothing triggers (CR 701.17b; Wick's Patrol's ruling). A card a
/// replacement effect puts elsewhere, even into its library, is milled (`MillResult::milled`). A replacement that changes the number (The Water Crystal's
/// "that many cards plus four instead", CR 614.6) changes what "in full" is: mill three becomes mill seven, and it
/// triggers only if seven were milled (the project owner's ruling, 2026-11-05). It chooses its target as it goes on the
/// stack, the milled cards included. Primal Witchstalker, Yathan Roadwatcher, Wick's Patrol, The Last Ronin (II) and
/// Kraven's Last Hunt (I) print it.
pub fn mill_then_reflexive(g: &mut dyn Game, item: &StackItem, count: u32, reflexive: AbilityRef) {
    let milled = g.mill_result(item.controller, count);
    if milled.milled.len() as u32 == milled.count {
        g.reflexive_trigger(item.object, item.controller, reflexive, Target::None);
    }
}

/// "Mill `N` cards. When you do, [the card's first delayed ability]" as the whole effect of a triggered ability or chapter: `mill_then_reflexive` of `N`
/// with the card's own delayed ability 0, chosen as it goes on the stack (CR 603.12), the milled cards included. Primal Witchstalker (4),
/// Yathan Roadwatcher (4), The Last Ronin (II, 4), Kraven's Last Hunt (I, 5) and Wick's Patrol (3) print it.
pub fn mill_then_reflexive_trigger<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    mill_then_reflexive(g, item, N, AbilityRef::delayed(item.ability.card, 0));
    Ok(())
}

/// "In any order" (CR 401.4): `player` puts `cards` on one `end` of their library (`DestinationKind::LibraryTop` or
/// `LibraryBottom`) in the order they choose, the first highest and the last lowest. Nobody is asked about fewer than two cards. The cards in
/// that order, for `put_into_library` or `arrange_library`. Bow of Nylea and Valakut Awakening put cards on the bottom,
/// Lim-Dul's Vault on either end.
pub fn ask_library_order(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    cards: &[ObjectId],
    end: DestinationKind,
) -> Result<Vec<ObjectId>, Suspend> {
    if cards.len() < 2 {
        return Ok(cards.to_vec());
    }
    let ask = RequestKind::DistributeCards {
        source,
        cards: cards.to_vec(),
        destinations: vec![Destination { kind: end, min: 0, max: u32::MAX, eligible: cards.to_vec() }],
        may_shuffle: false,
    };
    Ok(match g.ask(player, ask)? {
        Answer::Placements { placements, .. } if placements.first().is_some_and(|p| p.len() == cards.len()) => placements[0].clone(),
        _ => cards.to_vec(),
    })
}

/// "Reveal the top [`count`] cards of your library. Put all [`qualifies`] cards revealed this way into your hand and the rest on the
/// bottom of your library in any order" (CR 701.20a, 401.4), for the controller of the ability: every card revealed is shown, all
/// that qualify go to the hand together with nothing chosen (none may be left), and the player orders the rest, as
/// `ask_library_order` does. With fewer cards in the library all of them are revealed. A creature type among the qualities is
/// read by the caller through the source's words (CR 612.2). Tidal Courier (Merfolk) and Elder Pine of Jukai (land) print it.
pub fn reveal_top_all_to_hand_rest_to_bottom_in_any_order(
    g: &mut dyn Game,
    item: &StackItem,
    count: usize,
    qualifies: &dyn Fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    player_reveals_top_all_to_hand_rest_to_bottom_in_any_order(g, item.controller, item.object, count, qualifies)
}

/// `reveal_top_all_to_hand_rest_to_bottom_in_any_order` for `player`, whose effect has the source `source`: a replacement effect
/// has no spell or ability on the stack to name them. Sages of the Anima prints it (creature).
pub fn player_reveals_top_all_to_hand_rest_to_bottom_in_any_order(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
    qualifies: &dyn Fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    let revealed = top_of_library(g, player, count);
    g.reveal(player, &revealed);
    let (taken, rest): (Vec<ObjectId>, Vec<ObjectId>) = revealed.iter().partition(|&&c| qualifies(&g.chars(c)));
    g.return_to_hand_revealed(&taken);
    let order = ask_library_order(g, player, source, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(player, &[], &order);
    Ok(())
}

/// "Reveal the top card of your library and put it into your hand" (CR 701.20, 400.3): a move, not a draw. The card's mana
/// value as it was revealed (CR 608.2h), wherever a replacement then sends it (a commander to the command zone, CR 903.9b);
/// nothing from an empty library. Dark Confidant, Ad Nauseam and Caustic Bronco make the player lose life equal to it.
pub fn reveal_top_to_hand(g: &mut dyn Game, player: PlayerId) -> Option<u32> {
    let &top = top_of_library(g, player, 1).first()?;
    let value = g.mana_value(top);
    g.reveal(player, &[top]);
    g.return_to_hand_revealed(&[top]);
    Some(value)
}

/// "Put two target [permanents] on top of their owners' libraries" (CR 401.4): those still legal targets as the spell resolves (CR
/// 608.2b), at once, an owner of both ordering them. Rebuking Ceremony (artifacts) and Plow Under (lands) print it.
pub fn put_targets_on_top_of_their_owners_libraries(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = crate::targets::legal_objects(g, item);
    put_on_owners_libraries(g, item.object, &objects, LibraryPlace::Top)
}

/// "Put `objects` on top of their owners' libraries" or "on the bottom of their owners' libraries" (`place` is `Top` or `Bottom`,
/// CR 401.4): the objects go at once. Each owner orders their own, in turn order from the active player (CR 101.4), as
/// `ask_library_order` asks, and the first of an owner's cards is the topmost for `Top`. Rebuking Ceremony and Harmonic
/// Convergence put them on top; `put_all_creatures_on_the_bottom` puts them on the bottom.
pub fn put_on_owners_libraries(g: &mut dyn Game, source: ObjectId, objects: &[ObjectId], place: LibraryPlace) -> Result<(), Suspend> {
    let end = if matches!(place, LibraryPlace::Top) { DestinationKind::LibraryTop } else { DestinationKind::LibraryBottom };
    let owners: Vec<PlayerId> = g.state().apnap().collect();
    let mut order = Vec::new();
    for owner in owners {
        let theirs: Vec<ObjectId> = objects.iter().copied().filter(|&c| g.obj(c).owner == owner).collect();
        order.extend(ask_library_order(g, owner, source, &theirs, end)?);
    }
    g.put_into_library(&order, place);
    Ok(())
}

/// "Put all creatures on the bottom of their owners' libraries" (CR 401.4): every creature on the battlefield as the spell
/// resolves, by `put_on_owners_libraries`. Terminus and Hallowed Burial print it.
pub fn put_all_creatures_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = crate::effects::creatures_on_the_battlefield(g);
    put_on_owners_libraries(g, item.object, &creatures, LibraryPlace::Bottom)
}

/// Whether `card` is still the card it was and in exile (CR 400.7): "if it's still exiled", after it may have been cast or
/// played from there, or moved by a replacement effect. Beseech the Mirror, Etali, Primal Conqueror, Tersa Lightshatter and
/// Dragonhawk, Fate's Tempest ask it.
pub fn is_still_exiled(q: &dyn Query, card: ObjectId) -> bool {
    is_live(q, card) && q.obj(card).zone.is(ZoneKind::Exile)
}

/// The `cards` that are still exiled (`is_still_exiled`), in order. Crabomination, Dragonhawk, Fate's Tempest and cascade's
/// "put the rest on the bottom" ask it.
pub fn still_exiled(q: &dyn Query, cards: &[ObjectId]) -> Vec<ObjectId> {
    cards.iter().copied().filter(|&c| is_still_exiled(q, c)).collect()
}

/// "Each opponent exiles the top `count` cards of their library" (CR 101.4, 406.2): every opponent of `controller` still in
/// the game, the cards of all of them leaving together, face up. The cards that really reached exile (a replacement may send
/// one elsewhere). Ensign Pavel Chekov (X cards) and Malboro (three) print it.
pub fn each_opponent_exiles_top(g: &mut dyn Game, controller: PlayerId, count: usize) -> Vec<ObjectId> {
    let opponents: Vec<PlayerId> = g.state().opponents(controller).collect();
    let top: Vec<ObjectId> = opponents.iter().flat_map(|&opponent| top_of_library(g, opponent, count)).collect();
    g.exile_all(&top).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect()
}

/// "Exile the top card of `from`'s library. `caster` may cast it. If [they] don't, ..." (CR 608.2g, 601.2): the card is offered
/// only if it really reached exile and could be cast now (a land only face down, where it has morph or disguise, CR 601.3e;
/// any other card with a legal target for all it needs); it is
/// cast as the effect resolves, paying its costs. Whether it was cast, so the caller can do "if you don't"; a cast given up
/// (CR 734.1) is not a cast. The question is about the exiled card, and names it. An empty library exiles nothing, and nothing was cast. Chandra, Torch of Defiance (her own library)
/// and Vaan, Street Thief (the damaged player's) print it.
pub fn exile_top_may_cast(g: &mut dyn Game, from: PlayerId, caster: PlayerId) -> Result<bool, Suspend> {
    let Some(&top) = g.state().zone(Zone::library(from)).first() else { return Ok(false) };
    let exiled = g.exile(top);
    // Its costs paid, X announced: a ban some X lifts lets it be begun (CR 601.3a).
    if g.obj(exiled).zone.is(ZoneKind::Exile)
        && !g.cast_ways_during_resolution_as(exiled, CastTerms::default()).is_empty()
        && crate::effects::ask_may(g, caster, exiled, Purpose::Cast)?
    {
        return g.cast_during_resolution(exiled, None);
    }
    Ok(false)
}

/// "Exile the top `count` cards of `from`'s library. `who` may play them" under `grant` (CR 406, 305.1, 601.3): the cards
/// leave together, face up, and each that really reached exile (a replacement may send it elsewhere) can be played
/// under the grant, a land among them under the ordinary land-play rules. The cards still in exile. Laelia, the Blade
/// Reforged (one, this turn), Showdown of the Skalds (four, until the end of your next turn) and Mind's Desire print it.
pub fn exile_top_may_play(g: &mut dyn Game, from: PlayerId, count: usize, who: PlayerId, grant: PlayGrant) -> Vec<ObjectId> {
    let top = top_of_library(g, from, count);
    let mut exiled = Vec::new();
    for card in g.exile_all(&top) {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, who, grant);
            exiled.push(card);
        }
    }
    exiled
}

/// "Exile the top `count` cards of your library. Choose one of them. [Until ...] you may play that card" (CR 406, 305.1,
/// 601.3): the cards leave together, `player` chooses one of those that really reached exile (a replacement may send one
/// elsewhere), and only that card can be played, under `grant`; the others stay in exile unplayable. The card chosen, none
/// when nothing reached exile. Fireglass Mentor (until end of turn) and Heroes' Hangout (until the end of your next turn)
/// print it.
pub fn exile_top_choose_one_may_play(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize, grant: PlayGrant) -> Result<Option<ObjectId>, Suspend> {
    let top = top_of_library(g, player, count);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    let chosen = crate::choose::card(g, player, source, Purpose::Play, exiled)?;
    if let Some(card) = chosen {
        g.allow_play(card, player, grant);
    }
    Ok(chosen)
}

/// "Exile the top `count` cards of `from`'s library face down. `who` may look at and play [it / those cards]" under `grant`
/// (CR 406.3, 601.3, 305.1): `exile_face_down_may_look_and_play` of the top cards. The cards still in exile. Headliner Scarlett
/// (one, this turn) and Outrageous Robbery (X, for as long as they remain exiled) print it.
pub fn exile_top_face_down_may_look_and_play(g: &mut dyn Game, from: PlayerId, count: usize, who: PlayerId, grant: PlayGrant) -> Vec<ObjectId> {
    let top = top_of_library(g, from, count);
    exile_face_down_may_look_and_play(g, &top, who, grant)
}

/// "Exile the top card of your library face down. (You can't look at it.)" as a resolving ability's whole effect (CR 406.3): exiled with the
/// ability's source (CR 607.2a), and nobody may look at it. An empty library exiles nothing. Connecting the Dots, Knowledge Vault, Bomat
/// Courier, Kyren Archive and Moonring Mirror print it.
pub fn exile_top_card_face_down_unseen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = top_of_library(g, item.controller, 1);
    g.exile_face_down(&cards, Some(g.linked(item)));
    Ok(())
}

/// "Look at the top card of that player's library, then exile it face down. You may play that card for as long as it remains exiled, and
/// mana of any type can be spent to cast that spell" as a resolving ability's whole effect (CR 406.3, 601.3, 609.4b): that player is the
/// trigger's subject, and a land is played under the ordinary land-play rules (CR 305.1). Klaw, Master of Sound, Gonti, Canny Acquisitor,
/// Dream-Thief's Bandana and Blightwing Bandit print it.
pub fn exile_that_players_top_card_face_down_may_play_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        let grant = PlayGrant { lands: true, any_type: true, ..PlayGrant::CAST };
        exile_top_face_down_may_look_and_play(g, player, 1, item.controller, grant);
    }
    Ok(())
}

/// "Exile the top `count` cards of `from`'s library face down", exiled with the ability's source, whose text says "You may look at cards
/// exiled with this [permanent]" (CR 406.3, 607.2a): whoever controls the source may look at them, and one who once could still may.
/// Colfenor's Plans and Grimoire Thief print it.
pub fn exile_top_face_down_with_this(g: &mut dyn Game, item: &StackItem, from: PlayerId, count: usize) {
    let cards = top_of_library(g, from, count);
    let exiled = g.exile_face_down(&cards, Some(g.linked(item)));
    g.controller_may_look(&exiled);
}

/// "Exile [these cards] face down. `who` may look at and play [them]" under `grant` (CR 406.3, 601.3, 305.1): the cards leave
/// together face down, `who` looks at each that really reached exile (a replacement may send it elsewhere), and may play it under
/// the grant. The cards still in exile. Black Cat, Cunning Thief (two chosen cards of a looked-at nine) and Outrageous Robbery
/// (the top X) print it.
pub fn exile_face_down_may_look_and_play(g: &mut dyn Game, cards: &[ObjectId], who: PlayerId, grant: PlayGrant) -> Vec<ObjectId> {
    let exiled: Vec<ObjectId> =
        g.exile_face_down(cards, None).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).collect();
    g.look_at(who, &exiled);
    for &card in &exiled {
        g.allow_play(card, who, grant);
    }
    exiled
}

/// "Search [`owner`'s] library for a card and exile it face down, then [`owner`] shuffles. You may play that card for as long as it remains
/// exiled" (CR 701.23a, 406.3, 601.3): `you` search and may look at the card from then on, a land is played under the ordinary land-play
/// rules (CR 305.1), and the owner of the library shuffles it whatever was found (CR 701.23f). The search names no quality, so a card is
/// found whenever there is one (CR 701.23b, 701.23d). Praetor's Grasp (an opponent's library) and Hoarding Broodlord (your own) print it.
pub fn search_exile_face_down_may_play(g: &mut dyn Game, you: PlayerId, owner: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    let found = search(g, you, owner, source, SearchDestination::ExileFaceDown, crate::select::CARD)?;
    exile_face_down_may_look_and_play(g, &found, you, PlayGrant { lands: true, ..PlayGrant::CAST });
    g.shuffle(owner);
    Ok(())
}

/// "Exile the top `count` cards of your library. Until the end of your next turn, you may play [it / those cards]"
/// (`exile_top_may_play`): the grant is to play, not only cast, a land among them under the ordinary land-play rules, until the
/// cleanup step of `player`'s next turn (CR 514.2). The cards still in exile. Cori Mountain Monastery (one), Clockwork
/// Percussionist (one), The Legend of Roku (three) and Showdown of the Skalds (four) print it.
pub fn exile_top_play_until_end_of_next_turn(g: &mut dyn Game, player: PlayerId, count: usize) -> Vec<ObjectId> {
    let grant = PlayGrant { instead: None, lands: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    exile_top_may_play(g, player, count, player, grant)
}

/// "Search your library for a land card, put it onto the battlefield, then shuffle" as a resolving spell's or ability's whole
/// effect (CR 701.23, 701.24): its controller searches for any land card, it enters untapped, then they shuffle. Crop Rotation,
/// Knight of the Reliquary and Reap and Sow print it.
pub fn search_for_a_land_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, crate::select::LAND_CARD, false)?;
    Ok(())
}

/// "Search your library for a land card, put it onto the battlefield tapped, then shuffle" as a resolving ability's whole
/// effect (CR 701.23, 701.24): the ability's controller searches for any land card, it enters tapped, then they shuffle.
/// Elvish Reclaimer and Wight of the Reliquary print it.
pub fn search_for_a_land_onto_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, crate::select::LAND_CARD, true)?;
    Ok(())
}

/// "Search your library for an artifact card, put it onto the battlefield, then shuffle" as a resolving object's whole effect
/// (CR 701.23, 701.24): its controller searches, and may find nothing (CR 701.23b). Kuldotha Forgemaster, Tinker and Vexing
/// Puzzlebox print it.
pub fn search_for_an_artifact_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_battlefield(g, item.controller, item.object, crate::select::ARTIFACT_CARD, false)?;
    Ok(())
}

/// "Exile the top card of your library. You may play it until the end of your next turn" as a resolving ability's whole
/// effect: `exile_top_play_until_end_of_next_turn` for the ability's controller, one card. An empty library exiles nothing.
/// Clockwork Percussionist, Gundabad Opportunist and Snowslope Hunter print it.
pub fn exile_top_card_play_until_end_of_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_top_play_until_end_of_next_turn(g, item.controller, 1);
    Ok(())
}

/// "Exile the top two cards of your library. Until the end of your next turn, you may play those cards" as a resolving spell's
/// or ability's whole effect: `exile_top_play_until_end_of_next_turn` for its controller, two cards, or as many as the library
/// has (CR 609.3). Reckless Impulse, Wrenn's Resolve and Muerra, Trash Tactician print it.
pub fn exile_top_two_cards_play_until_end_of_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_top_play_until_end_of_next_turn(g, item.controller, 2);
    Ok(())
}

/// "Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card" as a
/// resolving spell's or ability's whole effect (CR 406, 514.2): both cards are exiled together and only the chosen one may be played,
/// a land under the ordinary land-play rules (CR 305.1), until the cleanup step of the controller's next turn. Heroes' Hangout,
/// Mishra's Research Desk, Riverwheel Sweep and Strongbox Raider print it.
pub fn exile_top_two_choose_one_play_until_end_of_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { instead: None, lands: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    exile_top_choose_one_may_play(g, item.controller, item.object, 2, grant)?;
    Ok(())
}

/// "Exile the top `N` cards of your library, then choose one of them. You may play that card this turn" (CR 701.13a, 514.2): the
/// chosen card, a land under the ordinary land-play rules, until the cleanup step. Magmatic Channeler and Fireglass Mentor print
/// it with two; Case of the Burning Masks with three.
pub fn exile_top_choose_one_play_this_turn<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    exile_top_choose_one_may_play(g, item.controller, item.object, N, grant)?;
    Ok(())
}

/// "Exile the top `count` cards of your library. You may play [it / those cards] this turn" (`exile_top_may_play`): the grant
/// is to play, not only cast, a land among them under the ordinary land-play rules, until the cleanup step (CR 514.2). The
/// cards still in exile. Laelia, the Blade Reforged, Emberheart Challenger and Experimental Synthesizer (one card each) print it.
pub fn exile_top_play_this_turn(g: &mut dyn Game, player: PlayerId, count: usize) -> Vec<ObjectId> {
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST };
    exile_top_may_play(g, player, count, player, grant)
}

/// "Exile the top card of your library. You may play it this turn" as a resolving ability's whole effect:
/// `exile_top_play_this_turn` for the ability's controller, one card. An empty library exiles nothing. Laelia, the Blade Reforged,
/// Emberheart Challenger, Experimental Synthesizer, Gwen Stacy's Ghost-Spider, Kirk, Commanding Officer, Chandra, Pyromaster,
/// Bell Borca, Spectral Sergeant and Urabrask, Heretic Praetor print it.
pub fn exile_top_card_play_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_top_play_this_turn(g, item.controller, 1);
    Ok(())
}

/// "Exile the top two cards of your library. You may play those cards this turn" as a resolving spell's or ability's whole effect:
/// `exile_top_play_this_turn` for its controller, two cards, a land among them included (CR 305.1, 514.2). A library with fewer
/// exiles what it has. Annie Flash, the Veteran, Bard Class, Birgi, God of Storytelling, Rob the Archives and Wild Wasteland print it.
pub fn exile_top_two_play_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_top_play_this_turn(g, item.controller, 2);
    Ok(())
}

/// "Mill a card. You may play that card this turn" as a resolving ability's whole effect (CR 701.17, 601.3, 305.1): the card the
/// mill moved, in the public zone it went to (CR 701.17c), is the object that may be played, a land under the ordinary land-play rules, until the cleanup
/// step (CR 514.2); with an empty library nothing is milled and nothing is granted. Tablet of Discovery and Ark of Hunger print it.
pub fn mill_a_card_and_play_it_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in g.mill(item.controller, 1) {
        g.allow_play(card, item.controller, PlayGrant { lands: true, expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "Exile the top `count` cards of your library. You may play [it / those cards] until your next end step"
/// (`exile_top_may_play`): the grant is to play, not only cast, so a land among them may be the turn's land drop (CR 305.1),
/// and it ends as `player`'s next end step begins (CR 500.4). The cards still in exile. Dragonhawk, Fate's Tempest (X cards),
/// Inti, Seneschal of the Sun (one) and Questing Druid's Seek the Beast (two) print it.
pub fn exile_top_play_until_your_next_end_step(g: &mut dyn Game, player: PlayerId, count: usize) -> Vec<ObjectId> {
    let grant = PlayGrant { lands: true, expiry: Expiry::UntilNextEndStepOf(player), ..PlayGrant::CAST };
    exile_top_may_play(g, player, count, player, grant)
}

/// "Exile the top card of your library. You may play that card for as long as you control [`source`]"
/// (`exile_top_may_play`): the grant is to play, not only cast, so a land may be the turn's land drop (CR 305.1), and it
/// lasts while `player` controls `source` on the battlefield, ending for good the first time they don't - it leaves,
/// phases out or changes controller - and does nothing if that is already so as it resolves (CR 611.2b,
/// `Expiry::WhileControls`). The card still in exile. Gwen Stacy and Lightning, Security Sergeant print it.
pub fn exile_top_play_while_you_control(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Vec<ObjectId> {
    let grant = PlayGrant { lands: true, expiry: Expiry::WhileControls(source), ..PlayGrant::CAST };
    exile_top_may_play(g, player, 1, player, grant)
}

/// "Exile the top card of your library. You may play that card until you exile another card with [`source`]"
/// (`exile_top_may_play`, CR 611.2a): the grant is to play, not only cast, so a land may be the turn's land drop (CR 305.1),
/// and it lasts until `player` exiles another card with `source` this way, whose own permission ends it
/// (`Expiry::UntilAnotherExiledWith`) - not when `source` leaves the battlefield. A card that did not reach exile ends
/// nothing. Superior Foes of Spider-Man and Furious Rise print it.
pub fn exile_top_play_until_another_exiled_with(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Vec<ObjectId> {
    let grant = PlayGrant { lands: true, expiry: Expiry::UntilAnotherExiledWith(source), ..PlayGrant::CAST };
    exile_top_may_play(g, player, 1, player, grant)
}

/// "[One] of `items` chosen at random": one is drawn from the game's own generator, so the same game picks
/// the same one; no draw is made when there is no choice. None from an empty list. Crabomination picks a card at random
/// from a graveyard and a hand, Chaos Defiler one of the creatures chosen, Ursine Monstrosity an opponent and Tersa
/// Lightshatter a card of her graveyard.
pub fn random_of<T: Copy>(g: &mut dyn Game, items: &[T]) -> Option<T> {
    match items.len() {
        0 => None,
        1 => items.first().copied(),
        n => items.get(g.choose_at_random(n)).copied(),
    }
}

/// "Shuffle that pile" (CR 406.3, 701.24a) of cards exiled face down: the same cards in an order drawn at random, one after another,
/// so that what is done with them next - put back on a library, manifested - tells no one which is which. No library is
/// shuffled. Triumph of Saint Katherine, Ghastly Conscription, Jeskai Infiltrator and Expose the Culprit print it.
pub fn shuffle_pile(g: &mut dyn Game, mut pile: Vec<ObjectId>) -> Vec<ObjectId> {
    let mut shuffled = Vec::with_capacity(pile.len());
    while !pile.is_empty() {
        let next = g.choose_at_random(pile.len());
        shuffled.push(pile.remove(next));
    }
    shuffled
}

/// "Exile [these] in a face-down pile, shuffle that pile" (CR 406.3, 701.24a): the cards that reached exile, in the shuffled order; a
/// token exiled is no card (CR 111.7). Ghastly Conscription and Jeskai Infiltrator then manifest them, Expose the Culprit cloaks them.
pub fn exile_in_a_shuffled_pile(g: &mut dyn Game, pile: &[ObjectId]) -> Vec<ObjectId> {
    let exiled = g.exile_face_down(pile, None).into_iter().filter(|&id| g.obj(id).zone.is(ZoneKind::Exile) && !g.obj(id).token).collect();
    let shuffled = shuffle_pile(g, exiled);
    g.end_sentence();
    shuffled
}

/// "Return an instant or sorcery card at random from your graveyard to your hand" (CR 400.7): the candidates are the instant and
/// sorcery cards in your graveyard as the ability resolves, one picked by `random_of`; with none, nothing. Charmbreaker Devils and
/// Exalted Flamer of Tzeentch print it, each at the beginning of your upkeep.
pub fn return_an_instant_or_sorcery_at_random_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = g
        .graveyard_of(you)
        .into_iter()
        .filter(|&card| instant_or_sorcery_card(&*g, card))
        .collect();
    if let Some(card) = random_of(g, &cards) {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

/// Whether `card` has the name `wanted`, the name of a card (CR 201.2a). A split card has the name of each half in
/// common with a card of that name (CR 201.2a, 201.4b: a player naming a split card names one of its halves).
pub fn card_has_name(q: &dyn Query, card: CardId, wanted: CardId) -> bool {
    let name = q.card(wanted).name;
    let def = q.card(card);
    def.name == name || def.split.is_some_and(|(left, right)| left.name == name || right.name == name)
}

/// The names the object `id` has (CR 201.2a): a Room on the battlefield those of its unlocked doors alone, and none at all
/// with neither unlocked (CR 709.5); any other split card both halves' (CR 709.4a); a copy that says "except its name is X"
/// only that (CR 707.9b), and so has one whose name an effect set (CR 612.8); and anything else its own name, one for each
/// of the two faces' names of a card written "A // B".
pub fn object_names(q: &dyn Query, id: ObjectId) -> Vec<&'static str> {
    let chars = q.chars(id);
    names_of(q.state(), id, chars, q.card(chars.card), q.state().obj(id))
}

/// The names an object has during the layer pass (CR 201.2a): the static ability of Captain Pike, Fullness of Time counts
/// lands by these names even while it defines Pike's own power and toughness.
pub fn object_names_in_layers(q: &dyn LayerQuery, id: ObjectId) -> Vec<&'static str> {
    let chars = q.chars(id);
    names_of(q.state(), id, chars, q.cards().get(chars.card), q.state().obj(id))
}

fn names_of(state: &GameState, id: ObjectId, c: Chars, def: &'static CardDef, obj: &Obj) -> Vec<&'static str> {
    if c.name_set() || (obj.face_down_values().is_none() && obj.copy.as_ref().is_some_and(|copy| copy.name.is_some())) {
        return vec![c.name];
    }
    if def.is_room() && obj.zone.is(ZoneKind::Battlefield) {
        return def.unlocked_doors(obj.marks.doors).map(|half| half.name).collect();
    }
    // One that has left is as it last was (CR 608.2h): a Room the names of the doors it had unlocked, "A // B" both.
    if def.is_room() && state.last_known(id).is_some() {
        return c.name.split(" // ").filter(|name| !name.is_empty()).collect();
    }
    if let Some((left, right)) = def.split {
        return vec![left.name, right.name];
    }
    c.name.split(" // ").filter(|name| !name.is_empty()).collect()
}

/// Whether the object `id` has the name `wanted` (CR 201.2a, 709.4a): "an object has the chosen name if one of its names is
/// the chosen name" (`object_names`). Anointed Peacekeeper's "sources with the chosen name", Tamiyo, Collector of Tales and any
/// card that asks of a permanent, a spell or a card in a zone whether it is named so.
pub fn object_has_name(q: &dyn Query, id: ObjectId, wanted: CardId) -> bool {
    let name = q.card(wanted).name;
    object_names(q, id).contains(&name)
}

/// "Reveal cards from the top of your library until you reveal a card that `qualifies`" (CR 701.20, 400.3):
/// `reveal_until_n` for one card. The card that qualified, if any, and the rest of the revealed cards in the order
/// revealed, for the caller to put "on the bottom of your library in a random order" (`Game::bottom_in_random_order`).
/// Raph & Mikey (a creature card), Heirloom Blade (a creature card sharing a type with the creature), Identity Echo (a
/// creature or planeswalker card), Oath of Druids (a creature card) and Indomitable Creativity (an artifact or creature
/// card) print it.
pub fn reveal_until(g: &mut dyn Game, player: PlayerId, qualifies: &dyn Fn(&dyn Query, ObjectId) -> bool) -> (Option<ObjectId>, Vec<ObjectId>) {
    let (found, rest) = reveal_until_n(g, player, 1, qualifies);
    (found.first().copied(), rest)
}

/// "Reveal cards from the top of your library until you reveal a nonland card [that `qualifies`]. You may cast that card without paying
/// its mana cost. Put all revealed cards not cast this way on the bottom of your library in a random order" (CR 701.20, 608.2g,
/// 401.4): the card is cast from the library, where it was revealed, and goes to the bottom with the others if it is not cast. A library
/// with no such card is revealed whole, and every card goes back. Neera, Wild Mage and Treasure Keeper (mana value 3 or less) print it.
pub fn reveal_until_nonland_cast_it_free_rest_to_bottom(
    g: &mut dyn Game,
    item: &StackItem,
    qualifies: &dyn Fn(&dyn Query, ObjectId) -> bool,
) -> Result<(), Suspend> {
    let you = item.controller;
    let (found, rest) = reveal_until(g, you, &|q, card| !q.chars(card).is(CardType::Land) && qualifies(q, card));
    if let Some(card) = found {
        crate::choose::cast_up_to_free(g, you, item.object, &[card], 1)?;
    }
    let mut revealed = rest;
    revealed.extend(found);
    rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

/// "Reveal cards from the top of your library until you reveal a nonland card. [`then`, given X], where X is that card's mana value.
/// Put the revealed cards on the bottom of your library in any order" (CR 701.20a, 202.3, 401.4): X is read before the cards move,
/// and is 0 when the whole library is revealed without finding a nonland card. Erratic Mutation and Goblin Machinist print it.
pub fn reveal_until_nonland_for_its_mana_value_then_bottom(
    g: &mut dyn Game,
    item: &StackItem,
    then: impl FnOnce(&mut dyn Game, i32),
) -> Result<(), Suspend> {
    let you = item.controller;
    // The first nonland card revealed; the cards revealed before it (all lands) are the rest.
    let (found, rest) = reveal_until(g, you, &|q, c| !q.chars(c).is(CardType::Land));
    let x = found.map_or(0, |card| g.mana_value(card) as i32);
    then(g, x);
    g.end_sentence();
    let mut revealed = rest;
    revealed.extend(found);
    let bottom = ask_library_order(g, you, item.object, &revealed, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &bottom);
    Ok(())
}

/// "Reveal cards from the top of your library until you reveal `n` cards that `qualifies`" (CR 701.20, 400.3): the cards
/// are revealed together from the top down to the `n`th that qualifies, or the whole library when it holds fewer (nothing
/// from an empty one, and nothing at all for `n` of 0). The cards that qualified, in the order revealed, and every other
/// revealed card, in the order revealed, for the caller to put where they go. A token the same resolution put there (Proteus
/// Staff) is no card (CR 108.2b) and is passed over (`GameState::library_cards`). Dack Fayden, Helping Hand (X creature cards,
/// X the number of opponents you have).
pub fn reveal_until_n(
    g: &mut dyn Game,
    player: PlayerId,
    n: usize,
    qualifies: &dyn Fn(&dyn Query, ObjectId) -> bool,
) -> (Vec<ObjectId>, Vec<ObjectId>) {
    let mut found: Vec<ObjectId> = Vec::new();
    let mut rest: Vec<ObjectId> = Vec::new();
    let mut shown: Vec<ObjectId> = Vec::new();
    for card in g.state().library_cards(player).collect::<Vec<_>>() {
        if found.len() == n {
            break;
        }
        shown.push(card);
        if qualifies(&*g, card) {
            found.push(card);
        } else {
            rest.push(card);
        }
    }
    if !shown.is_empty() {
        g.reveal(player, &shown);
    }
    (found, rest)
}

/// "Reveal cards from the top of your library until you reveal a card that `qualifies`. Put that card into your hand and exile
/// all other cards revealed this way" (CR 701.20a): two actions in the order written (CR 608.2c), the others going to exile
/// together. A miss reveals and exiles the whole library. The cards that did reach exile, for "lose 1 life for each of the
/// exiled cards" (one a replacement sends elsewhere is not an exiled card). Sacred Guide (a white card), Demonic Consultation
/// and Divining Witch (the named card), and Spoils of the Vault (the named card, with that life) print it.
pub fn reveal_until_to_hand_rest_exiled(g: &mut dyn Game, player: PlayerId, qualifies: &dyn Fn(&dyn Query, ObjectId) -> bool) -> Vec<ObjectId> {
    let (found, rest) = reveal_until(g, player, qualifies);
    if let Some(card) = found {
        g.return_to_hand_revealed(&[card]);
    }
    let moves: Vec<(ObjectId, Zone)> = rest.into_iter().map(|card| (card, Zone::exile(player))).collect();
    let mut exiled = g.move_together_revealed(&moves, MoveReason::Other);
    exiled.retain(|&card| g.obj(card).zone.is(ZoneKind::Exile));
    exiled
}

/// "Reveal cards from the top of your library until you reveal an artifact card. Put that card onto the battlefield and the rest
/// on the bottom of your library in a random order. [This] deals damage to you equal to the number of cards revealed this way"
/// (CR 701.20a, 401.4, 120.3a): the artifact card is one of the cards counted, one that can't enter among them, and with no
/// artifact card in the library every card is. Audacious Reshapers and Madcap Experiment print it.
pub fn reveal_until_artifact_onto_battlefield_rest_to_bottom_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (artifact, others) = reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Artifact));
    if let Some(card) = artifact {
        g.put_onto_battlefield(card, you, false)?;
    }
    rest_to_bottom_in_random_order(g, you, &others);
    let revealed = artifact.iter().count() + others.len();
    g.damage(item.object, Target::Player(you), revealed as u32);
    Ok(())
}

/// "Exile target [permanent]. Reveal cards from the top of your library until you reveal a creature or planeswalker card. Put that
/// card onto the battlefield and the rest on the bottom of your library in a random order." With the target illegal as the ability
/// resolves none of it happens (CR 608.2b). The exile and the reveal are separate steps (CR 608.2c): the card is found even when the
/// permanent could not be exiled, and a library holding no such card is revealed whole and put back in a random order (CR 701.20,
/// 401.4). Identity Echo and Jace, Multiverse Architect print it.
pub fn exile_first_target_then_reveal_until_a_creature_or_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.exile(target);
    let (found, rest) = reveal_until(g, you, &|q, card| {
        let c = q.chars(card);
        c.is(CardType::Creature) || c.is(CardType::Planeswalker)
    });
    if let Some(card) = found {
        g.put_onto_battlefield(card, you, false)?;
    }
    g.bottom_in_random_order(you, &rest);
    Ok(())
}

/// "Choose a card name. Exile the top six cards of your library, then reveal cards from the top of your library until you reveal
/// a card with the chosen name. Put that card into your hand and exile all other cards revealed this way" (CR 201.3): the
/// name comes first (CR 608.2c), and one of its cards among the six is exiled with them. Never a shuffle. Demonic
/// Consultation and Divining Witch print it.
pub fn choose_name_exile_top_six_reveal_until_name_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Answer::Name(Some(wanted)) = g.ask(you, RequestKind::ChooseName { source: item.object, looked_at: Vec::new(), suggestion: None, kind: NameKind::ANY })? else {
        return Ok(());
    };
    let top: Vec<ObjectId> = g.state().zone(Zone::library(you)).iter().take(6).copied().collect();
    g.exile_all(&top);
    reveal_until_to_hand_rest_exiled(g, you, &|q, card| card_has_name(q, q.chars(card).card, wanted));
    Ok(())
}

/// The order "all other cards revealed this way" go to the bottom of the library in: the order the player chooses ("in any
/// order", CR 401.4), or a random order (CR 401.4).
pub enum BottomOrder {
    Chosen,
    Random,
}

/// "You may instead choose land or nonland and reveal cards from the top of your library until you reveal a card of the
/// chosen kind, instead of drawing a card?" (CR 121.6, 614.1a): asked of the player whose draw would be replaced.
pub static REVEAL_UNTIL_KIND: Question = Question::new(
    "RevealUntilKind",
    "choose land or nonland and reveal cards until you reveal one of that kind, instead of drawing a card?",
    "That card goes into your hand and the other cards revealed on the bottom of your library. If you don't, the draw goes on as it was.",
    "Reveal instead",
    "Don't",
);

/// "Choose land or nonland and reveal cards from the top of your library until you reveal a card of the chosen kind. Put that
/// card into your hand and put all other cards revealed this way on the bottom of your library in any order" (CR 701.20,
/// 401.4), `card` being the source's definition, whose two labels are the kinds: the chosen card is put into the hand, not
/// drawn (CR 121.5), and with no card of the kind the whole library is revealed, `order` fixing where the rest go. Abundance
/// (`BottomOrder::Chosen`) and Pavel Chekov, First Posting (`BottomOrder::Random`) print it.
pub fn reveal_until_land_or_nonland(g: &mut dyn Game, player: PlayerId, source: ObjectId, card: CardId, order: BottomOrder) -> Result<(), Suspend> {
    let land = crate::choose::one_of(g, player, source, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0;
    let (found, rest) = reveal_until(g, player, &|q, c| q.chars(c).is(CardType::Land) == land);
    if let Some(found) = found {
        g.return_to_hand_revealed(&[found]);
    }
    match order {
        BottomOrder::Chosen => {
            let bottom = ask_library_order(g, player, source, &rest, DestinationKind::LibraryBottom)?;
            g.arrange_library(player, &[], &bottom);
        }
        BottomOrder::Random => rest_to_bottom_in_random_order(g, player, &rest),
    }
    Ok(())
}

/// "Reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield tapped and the rest
/// on the bottom of your library in a random order" (CR 701.20, 401.4): the cards are revealed together down to the first land card,
/// or the whole library when it holds none (then nothing enters); the land enters tapped under `player` and every other revealed card
/// goes to the bottom together. The Regalia and Janice Rand, Essential Aide print it.
pub fn reveal_until_a_land_onto_battlefield_tapped(g: &mut dyn Game, player: PlayerId) -> Result<(), Suspend> {
    let (lands, others) = reveal_until_n(g, player, 1, &|q, card| q.chars(card).is(CardType::Land));
    if let Some(&land) = lands.first() {
        g.put_onto_battlefield(land, player, true)?;
    }
    rest_to_bottom_in_random_order(g, player, &others);
    Ok(())
}

/// "Reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield tapped
/// and the rest on the bottom of your library in a random order" (CR 701.20, 401.4, 110.2a, 101.4): the cards are revealed
/// together down to the second land card, or the whole library when it holds fewer than two; the lands enter together under
/// `player`, tapped, and only the cards that were not one of them go to the bottom. U.S.S. Voyager, Lone Wanderer and Skyserpent
/// Seeker print it.
pub fn reveal_until_two_lands_onto_battlefield_tapped(g: &mut dyn Game, player: PlayerId) -> Result<(), Suspend> {
    reveal_until_lands_onto_battlefield_tapped(g, player, 2)
}

/// "Reveal cards from the top of your library until you reveal `n` land cards. Put those land cards onto the battlefield tapped
/// and the rest on the bottom of your library in a random order" (CR 701.20, 401.4, 110.2a, 101.4): the same as the two-land
/// form for any `n` (Open the Way's X). `n` of 0 reveals nothing (CR 609.3), and a library holding fewer lands than `n` is
/// revealed to its end.
pub fn reveal_until_lands_onto_battlefield_tapped(g: &mut dyn Game, player: PlayerId, n: usize) -> Result<(), Suspend> {
    let (lands, rest) = reveal_until_n(g, player, n, &|q, card| q.chars(card).is(CardType::Land));
    let entering: Vec<(ObjectId, PlayerId, bool)> = lands.into_iter().map(|land| (land, player, true)).collect();
    g.put_all_onto_battlefield_as(&entering)?;
    rest_to_bottom_in_random_order(g, player, &rest);
    Ok(())
}

/// "Exile cards from the top of your library until you exile a nonland card [that `qualifies`]" (CR 701.57a, 702.85a): each
/// card is exiled one at a time, face up, from the top until one is a nonland card `qualifies` accepts, or the library
/// is empty. Every card that really reached exile, in order (the qualifying one last), and the qualifying card if there
/// was one; a card a replacement effect sent elsewhere is neither. Cascade (a lesser mana value than the spell's) and
/// discover (a mana value of N or less) use it. With `by` every card exiled is remembered as exiled with that ability
/// (CR 607.2a), the lands as well.
pub fn exile_until_nonland(
    g: &mut dyn Game,
    player: PlayerId,
    by: Option<Linked>,
    qualifies: &dyn Fn(&dyn Query, ObjectId) -> bool,
) -> (Vec<ObjectId>, Option<ObjectId>) {
    exile_until(g, player, by, &|q, card| !q.chars(card).is(CardType::Land) && qualifies(q, card))
}

/// "Exile cards from the top of your library until you exile a [card that `qualifies`]" (CR 701.13a): the walk of
/// `exile_until_nonland` with no land gate, for a predicate a land can meet (a creature card: Dryad Arbor is one). Every
/// card that really reached exile, in order (the qualifying one last), and the qualifying card if there was one. The
/// Borg Queen's creature card and `exile_until_nonland` (cascade, discover) print it.
pub fn exile_until(
    g: &mut dyn Game,
    player: PlayerId,
    by: Option<Linked>,
    qualifies: &dyn Fn(&dyn Query, ObjectId) -> bool,
) -> (Vec<ObjectId>, Option<ObjectId>) {
    let mut exiled = Vec::new();
    // The top card: a token put into the library is none (CR 108.2b), and stays there (CR 111.8).
    while let Some(top) = g.state().library_top(player) {
        let moved = match by {
            Some(by) => g.exile_with(&[top], by, false).first().copied().unwrap_or(top),
            None => g.exile(top),
        };
        if !g.obj(moved).zone.is(ZoneKind::Exile) {
            continue;
        }
        exiled.push(moved);
        if qualifies(&*g, moved) {
            return (exiled, Some(moved));
        }
    }
    (exiled, None)
}

/// "`player` exiles cards from the top of their library until they have exiled cards with total mana value `least` or greater"
/// (CR 701.13a, 608.2c): one card at a time, X counting as 0 (CR 202.3e), until the mana values of those that really reached
/// exile add up to `least` or the library has no more cards. A card a replacement effect sent elsewhere was not exiled: it adds
/// nothing and is not among the cards returned, which are in the order exiled. Dream Harvest (5), Improvisation Capstone (4) and
/// Tasha's Hideous Laughter (20) print it.
pub fn exile_until_total_mana_value(g: &mut dyn Game, player: PlayerId, least: u32) -> Vec<ObjectId> {
    let mut exiled = Vec::new();
    let mut total = 0;
    while total < least {
        let Some(top) = g.state().library_top(player) else { break };
        let moved = g.exile(top);
        if g.obj(moved).zone.is(ZoneKind::Exile) {
            total += g.mana_value(moved);
            exiled.push(moved);
        }
    }
    exiled
}

/// "`player` exiles cards from the top of their library until they exile a nonland card" (CR 701.13a), whichever it is: the
/// nonland card, if there was one. Etali, Primal Conqueror, Black Widow, Super-Spy and Krang & Shredder print it.
pub fn exile_until_any_nonland(g: &mut dyn Game, player: PlayerId, by: Option<Linked>) -> Option<ObjectId> {
    exile_until_nonland(g, player, by, &|_, _| true).1
}

/// "An instant or sorcery card" as a search finds it (CR 205.2a, 701.23): the card's types as they are in the library, and as a
/// card milled into a graveyard has them, or a spell on the stack. Mystical Tutor and Wild Idea (Sanar, Unfinished Genius's
/// prepare spell) search for it; Gleam of Death takes them from among the cards it milled and Glamdring, Foe-hammer reduces
/// the cost of the spells that are them.
pub fn instant_or_sorcery_card(q: &dyn Query, card: ObjectId) -> bool {
    let chars = q.chars(card);
    chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
}

/// "The total number of instant and sorcery cards you own in exile and in your graveyard" (CR 108.3, 404.1): `player`'s, as they are
/// now; an exiled card face down has no type to count (CR 406.3a), and a token or a copy is no card. Beacon Bolt and Ral, Izzet
/// Viceroy print it.
pub fn instants_and_sorceries_owned_in_exile_and_graveyard(q: &dyn Query, player: PlayerId) -> usize {
    [Zone::exile(player), Zone::graveyard(player)]
        .into_iter()
        .flat_map(|zone| q.state().zone(zone).iter())
        .filter(|&&card| q.obj(card).is_card() && instant_or_sorcery_card(q, card))
        .count()
}

/// "An instant or sorcery spell" from the top of a library (CR 601.3), for a `PlayRule::LibraryTopSpells`: `instant_or_sorcery_card` of the
/// card as the spell it would be, each face judged on its own (CR 716.3a), so the Adventure of an Adventurer on top is one and its creature
/// face is not. Johann, Apprentice Sorcerer and Melek, Izzet Paragon print it.
pub fn instant_or_sorcery_spell(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    instant_or_sorcery_card(q, card)
}

/// "A card that has an Adventure" (CR 716.2, and the 2023-09-01 ruling) for a card in a hand, library, graveyard or exile: the card is an
/// adventurer card in every such zone, whether or not it was ever cast as an Adventure, and the card's own printing answers it, not the
/// characteristics it has where it is. A card exiled face down has no characteristics (CR 406.3a, 708.2), so it is not one, and a spell
/// on the stack is not found by it. Hearth Elemental counts them in a graveyard, Sentinel of Lost Lore takes them from exile and Howling
/// Galefang looks for them there.
pub fn card_has_an_adventure(q: &dyn Query, card: ObjectId) -> bool {
    let obj = q.state().obj(card);
    object_has_an_adventure(obj, q.card(obj.card))
}

/// `card_has_an_adventure` for an object and its printing, which a `LayerQuery` (a static ability's `affects`) has through its state and
/// card table (`q.cards().get(obj.card)`).
pub fn object_has_an_adventure(obj: &Obj, printing: &CardDef) -> bool {
    !obj.face_down_card() && printing.adventure.is_some()
}

/// "Shuffle all creature cards from your graveyard into your library" (Barishi, Rooting Kavu): only the creature cards of
/// `player`'s own graveyard (CR 404.1, by the characteristics they have there) go into the library, and it is shuffled
/// (CR 701.24). The other cards stay in the graveyard, and the library is shuffled even when no creature card moves (CR 701.24d).
pub fn shuffle_creature_cards_from_graveyard_into_library(g: &mut dyn Game, player: PlayerId) {
    let creatures: Vec<ObjectId> = g.state().graveyard_cards(player).filter(|&card| g.chars(card).is(CardType::Creature)).collect();
    g.put_into_library(&creatures, LibraryPlace::Top);
    g.shuffle(player);
}

/// "[Player] shuffles their graveyard into their library" (CR 701.24c): every card in the graveyard goes into the library
/// at once and the library is shuffled, which it is even when no card arrives. Emrakul, the Aeons Torn, Spirit Water
/// Revival and Quest for Ancient Secrets print it.
pub fn shuffle_graveyard_into_library(g: &mut dyn Game, player: PlayerId) {
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    g.put_into_library(&graveyard, LibraryPlace::Top);
    g.shuffle(player);
}

const SHUFFLE_TARGETS_IN: Question = Question::new(
    "ShuffleIntoLibrary",
    "shuffle the targeted cards from your graveyard into your library?",
    "If you don't, they stay in your graveyard",
    "Shuffle them in",
    "Leave them",
);

/// "You may shuffle up to [N] target cards from your graveyard into your library": every target from slot `first` on that is
/// still in the graveyard goes in at once. The "may" is asked as it resolves, and a yes shuffles the library even when none was
/// targeted or, with another target still legal, none is there any more (CR 701.24c-d). Cathartic Parting and Ghostly
/// Castigator (the back of Covetous Castaway) print it.
pub fn may_shuffle_targets_into_your_library(g: &mut dyn Game, item: &StackItem, first: usize) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = (first..item.target_count as usize).filter_map(|slot| crate::targets::object(g, item, slot)).collect();
    if !crate::effects::ask_may(g, you, item.object, Purpose::Ask(&SHUFFLE_TARGETS_IN))? {
        return Ok(());
    }
    g.put_into_library(&cards, LibraryPlace::Top);
    g.shuffle(you);
    Ok(())
}

/// "Put target card from a graveyard on the bottom of its owner's library" (CR 400.3): the first target goes there as the
/// ability resolves, if it is still the card that was targeted (CR 608.2b); the library it joins is its owner's, whatever
/// graveyard it was in. Paradox Shaper (a card from your graveyard) and Sundering Archaic (from a graveyard) print it, Blade of
/// the Swarm the same of "target exiled card with warp", from exile, Hide // Seek of an artifact or enchantment, and Nantuko
/// Tracer as a "you may".
pub fn put_first_target_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = crate::targets::object(g, item, 0) {
        g.put_into_library(&[card], LibraryPlace::Bottom);
    }
    Ok(())
}

/// "Shuffle target [permanent] into its owner's library" (CR 701.24a, 400.3), or "its owner shuffles it into their library": the
/// first target, if it is still legal as the ability resolves (CR 608.2b). Ice Magic, Living Library, Unravel the Aether, Deglamer
/// and Teferi Akosa of Zhalfir print it.
pub fn shuffle_first_target_in(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.put_into_library(&[permanent], LibraryPlace::ShuffledIn);
    Ok(())
}

/// "When this dies, put it on the bottom of its owner's library" (CR 400.7e): the card the ability's source became in the
/// graveyard, if it is still there - every card of a merged permanent, all of one owner (CR 702.140a), together (CR 731.3c) in
/// the order that owner arranges them (CR 401.4). Whether there was anything to put there, which is what "if you do" asks: it
/// was begun, wherever a replacement then sent the card (CR 118.12; a commander to the command zone, CR 903.9b). Chaos, the
/// Endless, Fell Horseman and The Spot, Living Portal print it.
pub fn put_what_this_became_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    put_what_this_became_into_library(g, item, LibraryPlace::Bottom)
}

/// "When this dies, put it on top of its owner's library" (CR 400.7e), and the other library placements of a card its source
/// became: the card the ability's source became in the graveyard or exile, if it is still there - every card of a merged
/// permanent, all of one owner (CR 702.140a), together (CR 731.3c), in the order that owner arranges them (CR 401.4). A library
/// it would be shuffled into is shuffled even when it is no longer there (CR 701.24c). Undying Beast and Dark Revenant put it on
/// top, Alabaster Dragon and Cavalier of Gales shuffle it in, and God-Eternal Rhonas, God-Eternal Oketra and Ilharg put it third
/// from the top (`LibraryPlace::FromTop(2)`). Returns whether there was a card.
pub fn put_what_this_became_into_library(g: &mut dyn Game, item: &StackItem, place: LibraryPlace) -> Result<bool, Suspend> {
    put_what_it_became_into_library(g, item.object, item.object, place)
}

/// `put_what_this_became_into_library` for another object: what `left` became, as an ability of `source` puts it (CR 400.7e,
/// 731.3c, 401.4). "Whenever a creature you control dies, put it on the bottom of its owner's library" (The Cauldron of
/// Eternity) puts the creature it is about.
pub fn put_what_it_became_into_library(g: &mut dyn Game, source: ObjectId, left: ObjectId, place: LibraryPlace) -> Result<bool, Suspend> {
    let cards = g.found_all_after_move(left);
    let owner = g.obj(left).owner;
    let arranged = match place {
        LibraryPlace::ShuffledIn if cards.is_empty() => {
            g.shuffle(owner);
            return Ok(false);
        }
        LibraryPlace::ShuffledIn => cards.clone(),
        LibraryPlace::Top | LibraryPlace::FromTop(_) => ask_library_order(g, owner, source, &cards, DestinationKind::LibraryTop)?,
        LibraryPlace::Bottom | LibraryPlace::BottomInRandomOrder => ask_library_order(g, owner, source, &cards, DestinationKind::LibraryBottom)?,
    };
    g.put_into_library(&arranged, place);
    Ok(!cards.is_empty())
}

const PUT_IT_INTO_LIBRARY: Question = Question::new("PutIntoLibrary", "put it into its owner's library?", "", "Put it", "Leave it");

/// "You may put it into its owner's library" as `put_what_this_became_into_library`: the controller of the ability is asked
/// (CR 603.5) only if there is a card the source became (CR 400.7e), or if the library would be shuffled, which it is even with no
/// card to put there (CR 701.24c); nothing happens on a no. Returns whether a card was put there.
pub fn may_put_what_this_became_into_library(g: &mut dyn Game, item: &StackItem, place: LibraryPlace) -> Result<bool, Suspend> {
    let nothing_to_do = place != LibraryPlace::ShuffledIn && g.found_all_after_move(item.object).is_empty();
    if nothing_to_do || !crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&PUT_IT_INTO_LIBRARY))? {
        return Ok(false);
    }
    put_what_this_became_into_library(g, item, place)
}

const TOP_OR_BOTTOM: Question = Question::new("PutOnTop", "put it on top of its owner's library?", "If you don't, it goes on the bottom", "Top", "Bottom");

/// "Its owner puts it on their choice of the top or bottom of their library": the owner of `object` (CR 108.3), not its
/// controller, chooses, and yes is the top. A spell on the stack leaves it without being countered (CR 701.6a does not
/// apply); anything else is put into the library (CR 401.1). Subtlety, Horned Loch-Whale, Plan for All Outcomes and Aether
/// Gust print it.
pub fn owner_puts_on_top_or_bottom(g: &mut dyn Game, source: ObjectId, object: ObjectId) -> Result<(), Suspend> {
    let owner = g.obj(object).owner;
    let top = crate::effects::ask_may(g, owner, source, Purpose::Ask(&TOP_OR_BOTTOM))?;
    if g.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == object) {
        g.remove_spell(object, if top { CounterTo::LibraryTop } else { CounterTo::LibraryBottom });
    } else {
        g.put_into_library(&[object], if top { LibraryPlace::Top } else { LibraryPlace::Bottom });
    }
    Ok(())
}

/// "For each [of `objects`], its owner puts it on their choice of the top or bottom of their library", all permanents: each owner (CR
/// 108.3), whoever controls them, chooses for all of theirs, the active player first and then the others in turn order, and then all
/// move at once (CR 101.4). One question for each owner, the top pile and then the bottom pile, each in the order they want (CR
/// 401.4). Aetherspouts (attacking creatures) and Tolarian Contempt (its targets) print it.
pub fn owners_put_each_on_top_or_bottom(g: &mut dyn Game, source: ObjectId, objects: &[ObjectId]) -> Result<(), Suspend> {
    let owners: Vec<PlayerId> = g.state().apnap().collect();
    let mut moving = Vec::new();
    let mut tops = Vec::new();
    crate::players::each_in_turn(g, &owners, |g, owner| {
        let theirs: Vec<ObjectId> = objects.iter().copied().filter(|&id| g.obj(id).owner == owner).collect();
        if theirs.is_empty() {
            return Ok(());
        }
        let pile = |kind| Destination { kind, min: 0, max: u32::MAX, eligible: theirs.clone() };
        let destinations = vec![pile(DestinationKind::LibraryTop), pile(DestinationKind::LibraryBottom)];
        let ask = RequestKind::DistributeCards { source, cards: theirs.clone(), destinations, may_shuffle: false };
        let (top, bottom) = match g.ask(owner, ask)? {
            Answer::Placements { placements, .. } => (placements[0].clone(), placements[1].clone()),
            _ => (Vec::new(), theirs),
        };
        moving.extend(top.iter().chain(&bottom).copied());
        tops.push((owner, top));
        Ok(())
    })?;
    g.put_into_library(&moving, LibraryPlace::Bottom);
    // All of them moved together to the bottom, in the order chosen; those chosen for the top are now lifted there. What a merged
    // permanent became is each of its cards (CR 731.3c).
    for (owner, top) in tops {
        let became: Vec<ObjectId> = top.iter().flat_map(|&id| g.became_all(id)).collect();
        let lifted: Vec<ObjectId> = g.state().library_cards(owner).filter(|card| became.contains(card)).collect();
        g.arrange_library(owner, &lifted, &[]);
    }
    Ok(())
}

/// "Target creature's owner puts it on their choice of the top or bottom of their library": the first target's owner
/// chooses (`owner_puts_on_top_or_bottom`). With its target gone the spell does not resolve (CR 608.2b). Uneasy Partings, Unlucky Drop, Lagoon
/// Breach (Horned Loch-Whale) and Run Behind print it.
pub fn owner_puts_first_target_on_top_or_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    owner_puts_on_top_or_bottom(g, item.object, creature)
}

/// "Target [permanent]'s owner puts it on their choice of the top or bottom of their library. Surveil `N`." as a spell's whole
/// effect: the owner chooses (`owner_puts_on_top_or_bottom`), then the caster surveils (CR 701.25), a new sentence (CR 608.2c). With
/// its only target illegal the spell does nothing at all, so there is no surveil then (CR 608.2b). Lost in Space (artifact or
/// creature) and Vanish from Sight (nonland permanent) print it.
pub fn owner_puts_first_target_on_top_or_bottom_then_surveil<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    owner_puts_on_top_or_bottom(g, item.object, permanent)?;
    g.end_sentence();
    crate::effects::surveil(g, item, N)
}

/// "Shuffles up to N target cards from their graveyard into their library" for the cards already chosen (CR 701.24a): they go
/// on top of their owners' libraries and `player`'s library is shuffled even when no card is left to go in, since the shuffle
/// is an instruction of its own. Rite of Renewal, Dwell on the Past and Stream of Consciousness print it of cards in a
/// graveyard; Piper's Melody and Renewing Touch of creature cards in their controller's graveyard.
pub fn shuffle_cards_into_library(g: &mut dyn Game, player: PlayerId, cards: &[ObjectId]) {
    g.put_into_library(cards, LibraryPlace::Top);
    g.shuffle(player);
}

/// "Target player shuffles up to four target cards from their graveyard into their library" (CR 701.24a, 115.1): the player is the
/// first target, the cards the second, all in that player's graveyard (`targets::card_in_their_graveyard`). With the player no
/// longer a legal target nothing is shuffled, the cards with it (CR 608.2b). Dwell on the Past and Stream of Consciousness print it.
pub fn target_player_shuffles_chosen_graveyard_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().spec_targets(item, 1).filter_map(|slot| crate::targets::object(g, item, slot)).collect();
    shuffle_cards_into_library(g, player, &cards);
    Ok(())
}

/// "Shuffle any number of target creature cards from your graveyard into your library" (CR 701.24a): the cards still legal go
/// into your library and it is shuffled even when none is left, a shuffle being an instruction of its own. Piper's Melody and
/// Renewing Touch print it.
pub fn shuffle_chosen_targets_into_your_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = crate::targets::legal_objects(g, item);
    shuffle_cards_into_library(g, item.controller, &cards);
    Ok(())
}

/// "Mill `count` cards, then return [`rule`] from your graveyard to your hand" (CR 701.17, 608.2c): the choice is made from the
/// whole graveyard as the mill left it, a card just milled included, and is not a target. One is returned whenever the rule
/// finds one, unless `rule` lets none be chosen (an "up to one" for a "you may": Say Its Name). Takenuma, Abandoned Mire (a
/// creature or planeswalker card) and Fell Gravship (a creature or Spacecraft card) print it.
pub fn mill_then_return_a_card(g: &mut dyn Game, item: &StackItem, count: u32, rule: Selection) -> Result<(), Suspend> {
    g.mill(item.controller, count);
    g.end_sentence();
    return_a_card_from_your_graveyard(g, item, rule)
}

/// "Return [`rule`] from your graveyard to your hand" (CR 400.7): the choice is made on resolution from the whole graveyard as it
/// stands, and is not a target. One is returned whenever the rule finds one, unless `rule` lets none be chosen (an "up to one"
/// for a "you may"). `mill_then_return_a_card` follows a mill with it; Under the Skin follows a manifest dread with it.
pub fn return_a_card_from_your_graveyard(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = crate::choose::select(g, you, item.object, Purpose::PutIntoHand, graveyard, rule)?;
    g.return_to_hand(&chosen);
    Ok(())
}

/// "You may put a [kind of] card from your graveyard on top of your library" (CR 608.2d): `return_a_card_from_your_graveyard`, the
/// card put on top of the library instead of into the hand. It is not a target, and the choice is made from the whole graveyard as
/// it stands, so a card milled by the sentence before may be chosen. Glowspore Shaman (a land card) and Halo-Charged Skaab (an
/// instant, sorcery, or battle card) print it after a mill.
pub fn put_a_card_from_your_graveyard_on_top(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(you).collect();
    let chosen = crate::choose::select(g, you, item.object, Purpose::PutOnTop, graveyard, rule)?;
    g.put_into_library(&chosen, LibraryPlace::Top);
    Ok(())
}

/// "Mill `count` cards, then return a [kind of] card from your graveyard to the battlefield tapped" as a whole ability effect
/// (CR 701.17a, 608.2c, 400.7): the graveyard is read after the mill, so a card just milled may be chosen. The card does not target;
/// one is chosen, by `rule` (`select::land_cards(select::as_many_as_can(1))`), whenever the graveyard holds a card it allows, unless
/// `rule` lets none be chosen (an "up to one" for a "you may": Teval, the Balanced Scale); it comes back under its owner's control,
/// tapped. Port of Karfell (four, a creature) and Blossoming Tortoise (three, a land) print it.
pub fn mill_then_return_a_card_to_the_battlefield_tapped(g: &mut dyn Game, item: &StackItem, count: u32, rule: Selection) -> Result<(), Suspend> {
    let you = item.controller;
    g.mill(you, count);
    g.end_sentence();
    put_a_card_from_your_graveyard_onto_the_battlefield(g, item, rule, true)
}

/// "Return [`rule`] from your graveyard to the battlefield" (CR 400.7, 608.2d): `return_a_card_from_your_graveyard`, the card put
/// onto the battlefield untapped under the controller of the spell or ability instead of into their hand. Concoct follows a
/// surveil with it, and `you_mill_then_return_a_creature_card_to_the_battlefield` a mill, each for a creature card.
pub fn return_a_card_from_your_graveyard_to_the_battlefield(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    put_a_card_from_your_graveyard_onto_the_battlefield(g, item, rule, false)
}

/// "Mill `N` cards, then return a creature card from your graveyard to the battlefield" (CR 701.17a, 608.2c, 608.2d): the mill is
/// complete first, so a creature card it put into your graveyard can be the one returned. The card is chosen on resolution, not
/// targeted, whenever there is one, and enters untapped under your control. Dim Oubliette (three), Incarnation Technique and Sauron,
/// Lord of the Rings (five) print it.
pub fn you_mill_then_return_a_creature_card_to_the_battlefield<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, N);
    return_a_card_from_your_graveyard_to_the_battlefield(g, item, crate::select::creature_cards(crate::select::as_many_as_can(1)))
}

/// The choice and the move of the functions above that return a card to the battlefield: one card `rule` allows, from the graveyard as it
/// stands, tapped or not (CR 608.2d, 110.2a). Black Sun's Twilight returns a creature card tapped with it.
pub fn put_a_card_from_your_graveyard_onto_the_battlefield(g: &mut dyn Game, item: &StackItem, rule: Selection, tapped: bool) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard = g.state().graveyard_cards(you).collect();
    if let Some(&card) = crate::choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, rule)?.first() {
        g.put_onto_battlefield(card, you, tapped)?;
    }
    Ok(())
}

/// "Mill two cards, then put a +1/+1 counter on this creature for each artifact and/or creature card in your graveyard"
/// (CR 701.17a, 608.2c, 122.1): the count is made after the mill, in the whole graveyard as the mill left it, so a milled
/// card counts, and a card that is both an artifact and a creature counts once. Ceti Eel and Ooze Patrol print it.
pub fn mill_two_then_counters_for_each_artifact_or_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 2);
    g.end_sentence();
    let amount = {
        let q: &dyn Query = g;
        q.state()
            .graveyard_cards(item.controller)
            .filter(|&id| q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Creature))
            .count() as i32
    };
    g.add_counters_together(&[(item.object, CounterKind::PlusOne, amount)]);
    Ok(())
}

/// Mills the payer's top cards as a part of a cost (CR 701.17a): nothing is chosen for it, it can't be paid with fewer cards in
/// the library than it mills (CR 701.17b), and a card a replacement effect puts elsewhere was milled all the same.
static MILL: pay::PayRule = pay::PayRule {
    does: pay::Does::new(pay::Act::Remove, pay::Zones::LIBRARY, pay::Zones::GRAVEYARD),
    able: |q, p| q.state().zone(Zone::library(p.payer())).len() >= p.n as usize,
    pay: |g, p, _| {
        let milled = g.mill_result(p.payer(), p.n).milled;
        Ok((milled.len() >= p.n as usize).then_some(milled))
    },
    words: |_, p| if p.n == 1 { "Mill a card".into() } else { format!("Mill {} cards", p.n) },
    told: Some((CostPaymentKind::Library, Purpose::Choose)),
    ..pay::PayRule::NOTHING
};

/// "Mill a card" or "Mill `n` cards" as a cost (CR 701.17b, 118.3), joined to the rest of it with `Cost::and`. The Warring
/// Triad ("Mill a card") and Rot Farm Skeleton ("Mill four cards") print it.
pub const fn mill_cost(n: u32) -> Cost {
    Cost { parts: pay::PayParts::of(pay::PayPart::new(&MILL, n)), ..Cost::NONE }
}

/// Exiles the payer's top cards as a part of a cost (CR 118.3): nothing is chosen for it, and it can't be paid with fewer cards in
/// the library. Paid after the other parts, so the cards aren't seen before the rest is paid (CR 401.2, 601.2h).
static EXILE_TOP: pay::PayRule = pay::PayRule {
    does: pay::Does { last: true, ..pay::Does::new(pay::Act::Remove, pay::Zones::LIBRARY, pay::Zones::EXILE) },
    able: |q, p| q.state().zone(Zone::library(p.payer())).len() >= p.n as usize,
    pay: |g, p, _| {
        let top = crate::top_of_library(g, p.payer(), p.n as usize);
        if top.len() < p.n as usize {
            return Ok(None);
        }
        Ok(Some(p.exile(g, &top)))
    },
    words: |_, p| if p.n == 1 { "Exile the top card of your library".into() } else { format!("Exile the top {} cards of your library", p.n) },
    ..pay::PayRule::NOTHING
};

/// "Exile the top card of your library" or "Exile the top `n` cards of your library" as a cost (CR 118.3, 601.2h), joined to the
/// rest of it with `Cost::and`. Royal Herbalist, Storm Elemental and Phyrexian Devourer print it.
pub const fn exile_top_cost(n: u32) -> Cost {
    Cost { parts: pay::PayParts::of(pay::PayPart::new(&EXILE_TOP, n)), ..Cost::NONE }
}

/// "Reveal the top four cards of your library. You may put a creature card and/or a land card from among them into your hand. Put
/// the rest into your graveyard." (CR 701.20a, 608.2d, 404.3): up to one of each, both chosen with the four cards in view before
/// either moves (the ruling: none, a creature, a land, or both). A card that is both (Dryad Arbor) can be the creature or the land
/// but not both, so the land is chosen from the rest. The cards taken go to the hand revealed; the others go to the graveyard
/// together. In the Presence of Ages, Relentless Pursuit and Kiora, Master of the Depths print it.
pub fn reveal_four_and_take_a_creature_and_or_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = crate::select::creature_cards(crate::select::up_to(1));
    reveal_top_take_a_card_and_or_a_card(g, item, 4, creature, crate::select::land_cards(crate::select::up_to(1)))
}

/// "Reveal the top `count` cards of your library. You may put a [first] card and/or a [second] card from among them into your
/// hand. Put the rest into your graveyard." (CR 701.20a, 608.2d, 404.3): up to one of each, both chosen with every card in view
/// before either moves (`choose::a_card_and_or_a_card`: a card that is both kinds is one or the other), the cards taken moved to
/// the hand revealed and the rest to the graveyard together. A short library shows what it has (CR 609.3). Benefaction of Rhonas
/// (five, a creature and an enchantment) and `reveal_four_and_take_a_creature_and_or_a_land`'s cards print it.
pub fn reveal_top_take_a_card_and_or_a_card(
    g: &mut dyn Game,
    item: &StackItem,
    count: usize,
    first: Selection,
    second: Selection,
) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, count);
    g.reveal(you, &revealed);
    let taken = crate::choose::a_card_and_or_a_card(g, you, item.object, Purpose::PutIntoHand, revealed.clone(), first, second)?;
    g.return_to_hand_revealed(&taken);
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|card| !taken.contains(card)).collect();
    g.put_into_graveyard(&rest);
    Ok(())
}

/// "You may exile this spell and four cards named [this one] from your graveyard. If you do, search your library for a
/// [`subtype`] creature card, put it onto the battlefield, then shuffle." (CR 701.13, 701.23): the part of the spell after its
/// first sentence, an instruction of its own. The exile is one action of five objects - this spell and exactly four cards whose
/// name is `card`'s (CR 201.2) - so it is offered only when the graveyard holds all four (CR 608.2d), its controller choosing
/// which four when there are more, and it is one exile (CR 101.4): the spell leaves the stack for exile rather than its owner's
/// graveyard. "If you do" (CR 608.2c) searches only when all five objects were exiled; a copy of the spell is exiled too, and
/// ceases to exist (the rulings). The creature type, a `lands::sub` number, is read through the spell's words, as they last were
/// once it is exiled (CR 612, 400.7); `called` is the printed type and "creature", `quality` the type with its article. A search
/// that finds nothing still shuffles. Sphinx's Approach and Dragon's Approach print it.
pub fn may_exile_this_and_four_namesakes_to_search_for_a_creature(
    g: &mut dyn Game,
    item: &StackItem,
    card: &'static CardDef,
    subtype: u16,
    called: &'static str,
    quality: &'static str,
    ask: &'static Question,
) -> Result<(), Suspend> {
    let you = item.controller;
    let name = g.card_id(card);
    let named: Vec<ObjectId> = g.state().zone(Zone::graveyard(you)).iter().copied().filter(|&c| object_has_name(g, c, name)).collect();
    if named.len() < 4 || !crate::effects::ask_may(g, you, item.object, Purpose::Ask(ask))? {
        return Ok(());
    }
    // Exactly four of the named cards, the controller's choice (CR 608.2d).
    let four = crate::select::cards(crate::select::exactly(4)).with(crate::select::named(name)).called("cards");
    let mut exiled = crate::choose::select(g, you, item.object, Purpose::Exile, named, four)?;
    exiled.push(item.object);
    if g.exile_all(&exiled).len() != exiled.len() {
        return Ok(());
    }
    g.end_sentence();
    let rule = Selection::new(crate::select::up_to(1))
        .with(crate::select::CREATURE)
        .with(crate::select::part(&(creature_type_word as SelectFn), u32::from(subtype), quality))
        .called(called);
    find_to_battlefield(g, you, item.object, rule, false)?;
    Ok(())
}

/// A card of the creature type numbered `subtype` (`lands::sub`), the word read through the asking text (CR 612).
fn creature_type_word(q: &dyn Query, choice: &Choice, subtype: u32) -> Verdict {
    let kind = crate::lands::word(q, choice.source, subtype as u16);
    Verdict::each(choice, |card| q.chars(card).has_subtype(kind))
}
