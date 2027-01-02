use cantrip_api::*;
use cantrip_mechanics::{choose, copy, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for an instant or sorcery card?",
    "Reveal it and put it into your hand, then shuffle. If you don't, you may still take one from your graveyard",
    "Search both",
    "Graveyard only",
);

const INSTANT_OR_SORCERY_CARD: Selection = select::instant_or_sorcery_cards(select::up_to(1));

/// The search of "outside the game" (CR 400.11b): up to one instant or sorcery card you own there, revealed and put into your
/// hand. Whether one was taken; with no card outside the game nothing is asked.
fn take_one_from_outside_the_game(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let you = item.controller;
    let outside = g.outside_the_game(you);
    let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, outside, INSTANT_OR_SORCERY_CARD)?;
    g.reveal(you, &chosen);
    g.bring_into_hand_revealed(&chosen);
    Ok(!chosen.is_empty())
}

/// "Search your library, graveyard, and/or outside the game for an instant or sorcery card you own, reveal it, and put it into
/// your hand. If you search your library this way, shuffle." (CR 701.23a-b, 400.11b, 701.20a, 701.24a): any of the three may be
/// searched, one card taken in all. The cards outside the game are offered first; with none taken there, the library may be
/// searched together with the graveyard, and a player who finds nothing there, having seen the library, may still take the card
/// outside the game. A player who leaves the library alone may leave the graveyard's cards too: they then searched only outside
/// the game and found nothing (CR 701.23b, 701.23j), so this is not `library::search_zone_and_or_library`, which has a player who
/// searches only the graveyard find a card there.
fn search_library_graveyard_and_outside(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if take_one_from_outside_the_game(g, item)? {
        return Ok(());
    }
    let graveyard = Zone::graveyard(you);
    let searched_library = library::ask_may_search(g, you, item.object, &ASK)?;
    let found = if searched_library {
        library::search_with(g, you, you, item.object, SearchDestination::Hand, INSTANT_OR_SORCERY_CARD, &[graveyard])?
    } else {
        let cards: Vec<ObjectId> = g.state().zone(graveyard).iter().copied().filter(|&card| g.obj(card).is_card()).collect();
        let fits = cards.iter().any(|&card| g.chars(card).is(CardType::Instant) || g.chars(card).is(CardType::Sorcery));
        if fits { choose::select(g, you, item.object, Purpose::PutIntoHand, cards, INSTANT_OR_SORCERY_CARD)? } else { Vec::new() }
    };
    if found.is_empty() {
        if searched_library {
            take_one_from_outside_the_game(g, item)?;
        }
    } else {
        g.reveal(you, &found);
        library::put_found_into_hand(g, you, &found, true);
    }
    if searched_library {
        g.shuffle(you);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_an_instant_or_sorcery_from_your_hand),
        copy::may_copy_the_cast_spell,
        "Whenever you cast an instant or sorcery spell from your hand, you may copy that spell. You may choose new targets for the copy.",
    )],
    ..oracle::INVOCATION_OF_THE_FOUNDERS
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search_library_graveyard_and_outside,
        "When this Siege enters, search your library, graveyard, and/or outside the game for an instant or sorcery card you own, reveal it, and put it into your hand. If you search your library this way, shuffle.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_ARCAVIOS
};
