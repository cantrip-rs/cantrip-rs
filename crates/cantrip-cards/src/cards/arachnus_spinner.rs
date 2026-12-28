use cantrip_api::*;
use cantrip_mechanics::{library, lands, select, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

const SEARCH_LIBRARY_TOO: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for Arachnus Web?",
    "Put it onto the battlefield attached to the target creature, then shuffle. If you don't, you search only your graveyard and must take a card that fits",
    "Search both",
    "Graveyard only",
);

/// "Search your graveyard and/or library for a card named Arachnus Web and put it onto the battlefield attached to target creature.
/// If you search your library this way, shuffle." (CR 701.23, 701.24): the search may find none (CR 701.23b), and the library is
/// shuffled only when it was searched. A card found that can't enchant the target creature (one with protection from enchantments) stays
/// where it is (CR 303.4i). With the target gone the ability does not resolve (CR 608.2b), so nothing is searched.
fn search_for_arachnus_web_attached_to_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(host) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let rule = select::cards(select::up_to(1)).with(select::named(g.card_id(&super::arachnus_web::CARD)));
    let (found, searched_library) =
        library::search_zone_and_or_library(g, you, item.object, &[Zone::graveyard(you)], SearchDestination::Battlefield, Purpose::PutOntoBattlefield, &SEARCH_LIBRARY_TOO, rule)?;
    for card in found {
        g.put_onto_battlefield_attached(card, you, host)?;
    }
    g.end_sentence();
    if searched_library {
        g.shuffle(you);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        // "Tap an untapped Spider you control": any untapped Spider, Arachnus Spinner itself included (Scryfall ruling).
        tap_untapped(1, untapped_subtype_you_control::<{ lands::sub(Subtype::Spider) }>),
        search_for_arachnus_web_attached_to_target_creature,
        "Tap an untapped Spider you control: Search your graveyard and/or library for a card named Arachnus Web and put it onto the battlefield attached to target creature. If you search your library this way, shuffle.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ARACHNUS_SPINNER
};
