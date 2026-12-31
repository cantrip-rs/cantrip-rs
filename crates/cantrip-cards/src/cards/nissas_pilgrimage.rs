use cantrip_api::*;
use cantrip_mechanics::{library, select, spell_mastery};
use cantrip_oracle as oracle;

/// "Basic Forest cards" (CR 205.4a, 205.3i, 701.23b), Forest read through the words of the spell (CR 612.2).
const TWO: select::Selection = select::Selection::of(select::up_to(2), &[select::basic_land_of_type(Subtype::Forest)]).called("basic Forest");
const THREE: select::Selection = select::Selection::of(select::up_to(3), &[select::basic_land_of_type(Subtype::Forest)]).called("basic Forest");

/// "Search your library for up to two basic Forest cards, reveal those cards, and put one onto the battlefield tapped and the rest
/// into your hand. Then shuffle." with "Spell mastery - If there are two or more instant and/or sorcery cards in your graveyard,
/// search your library for up to three basic Forest cards instead of two." (CR 207.2c, 608.2h, 701.23, 701.24): asked as the spell
/// resolves, when it is still on the stack. A lone card found goes onto the battlefield tapped.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = if spell_mastery(g, item.controller) { THREE } else { TWO };
    library::search_two_one_onto_battlefield_tapped_other_into_hand(g, item, rule)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::NISSAS_PILGRIMAGE };
