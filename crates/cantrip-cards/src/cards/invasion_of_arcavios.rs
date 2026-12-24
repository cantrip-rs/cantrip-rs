use cantrip_api::*;
use cantrip_mechanics::{choose, copy, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for an instant or sorcery card?",
    "Reveal it and put it into your hand, then shuffle. If you don't, you search only your graveyard and must take a card that fits",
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
/// searched, one card taken in all. The cards outside the game are offered first; with none taken there, the library and
/// graveyard are searched as every "and/or" search searches them. A player who finds nothing there, having seen the library,
/// may still take the card outside the game.
fn search_library_graveyard_and_outside(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if take_one_from_outside_the_game(g, item)? {
        return Ok(());
    }
    let (found, searched_library) = library::search_zone_and_or_library(
        g,
        you,
        item.object,
        &[Zone::graveyard(you)],
        SearchDestination::Hand,
        Purpose::PutIntoHand,
        &ASK,
        INSTANT_OR_SORCERY_CARD,
    )?;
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
