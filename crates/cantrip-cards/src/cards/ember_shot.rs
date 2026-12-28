use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Ember Shot deals 3 damage to any target. Draw a card." The damage is the first sentence and the draw the second. The only target
/// is the spell's whole reason to resolve: once it is illegal the spell does nothing at all, so no card is drawn (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<3>(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], effect), ..oracle::EMBER_SHOT };
