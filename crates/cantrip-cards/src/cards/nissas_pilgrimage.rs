use cantrip_api::*;
use cantrip_mechanics::{library, select, spell_mastery};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic Forest cards, reveal those cards, and put one onto the battlefield tapped and the rest into
/// your hand. Then shuffle." Spell mastery (CR 207.2c): three instead of two if two or more instant and/or sorcery cards are in the
/// graveyard as it resolves.
fn search_forests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let most = if spell_mastery(g, item.controller) { 3 } else { 2 };
    let rule = select::cards(select::up_to(most)).with(select::basic_land_of_type(Subtype::Forest)).called("basic Forest card");
    library::search_two_one_onto_battlefield_tapped_other_into_hand(g, item, rule)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_forests),
    ..oracle::NISSAS_PILGRIMAGE
};
