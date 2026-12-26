use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const SEARCH_FOR_AN_AURA: Question = Question::new(
    "SearchForAura",
    "search your library for an Aura card?",
    "One that could enchant the creature that attacks alone; it enters attached to that creature",
    "Search",
    "Don't search",
);

/// "You may search your library for an Aura card that could enchant that creature, put it onto the battlefield attached to that
/// creature, then shuffle." (CR 701.23a, 303.4f, 701.24a): nothing is targeted, so hexproof and shroud do not matter; protection
/// does (CR 702.16c, `Game::could_enter_attached`). Once the creature has left, no Aura could enchant it, and the library may still
/// be searched and is shuffled.
fn may_search_for_an_aura_that_could_enchant_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if !library::ask_may_search(g, you, item.object, &SEARCH_FOR_AN_AURA)? {
        return Ok(());
    }
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let shown = library::searched_cards(g, you);
    let eligible: Vec<ObjectId> =
        shown.iter().copied().filter(|&card| g.chars(card).has_subtype(aura) && g.could_enter_attached(card, you, creature)).collect();
    let rule = Selection::listed(select::up_to(1), &shown, eligible).called("Aura");
    for card in library::search(g, you, you, item.object, SearchDestination::Battlefield, rule)? {
        g.put_onto_battlefield_attached(card, you, creature)?;
    }
    g.shuffle(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::EXALTED,
        triggered(
            triggers::CREATURE_YOU_CONTROL_ATTACKS_ALONE,
            may_search_for_an_aura_that_could_enchant_it,
            "Whenever a creature you control attacks alone, you may search your library for an Aura card that could enchant that creature, put it onto the battlefield attached to that creature, then shuffle.",
        ),
    ],
    ..oracle::SOVEREIGNS_OF_LOST_ALARA
};
