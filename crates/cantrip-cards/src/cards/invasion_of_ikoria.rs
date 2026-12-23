use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_onto_battlefield;
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library and graveyard for a non-Human creature card with mana value X or less?",
    "Put it onto the battlefield, then shuffle. If you don't, you search only your graveyard and must take a card that fits",
    "Search both",
    "Graveyard only",
);

/// "Search your library and/or graveyard for a non-Human creature card with mana value X or less and put it onto the
/// battlefield. If you search your library this way, shuffle." (CR 701.23, 701.24a, 107.3m): the X the Siege was cast with, which the
/// permanent keeps.
fn find_a_non_human_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let rule = Selection::new(select::up_to(1))
        .with(select::NON_HUMAN_CREATURE)
        .with(select::mana_value_at_most(g.obj(item.object).x as u32))
        .called("non-Human creature");
    search_zone_and_or_library_onto_battlefield(g, you, item.object, &[Zone::graveyard(you)], &ASK, rule)
}

/// "Each non-Human creature you control" (CR 205.3m, 109.5), Zilortha itself among them.
fn non_human_creature_you_control(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    let human = q.words(asker.source).subtype(Subtype::Human);
    let chars = q.chars(creature);
    q.controller(creature) == asker.controller && chars.is(CardType::Creature) && !chars.has_subtype(human)
}

/// Zilortha: "For each non-Human creature you control, you may have that creature assign its combat damage as though it weren't
/// blocked." (CR 510.1c), chosen creature by creature as combat damage is assigned.
pub static BACK: CardDef = CardDef { damage_as_though_unblocked: &[non_human_creature_you_control], ..oracle::ZILORTHA_APEX_OF_IKORIA };

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        find_a_non_human_creature,
        "When this Siege enters, search your library and/or graveyard for a non-Human creature card with mana value X or less and put it onto the battlefield. If you search your library this way, shuffle.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_IKORIA
};
