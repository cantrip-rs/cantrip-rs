use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target creature spell. Draw a card, then discard a card." (CR 121.1, 701.9): you draw and then discard,
/// only while the spell was a legal target as this resolves.
fn counter_then_draw_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cantrip_mechanics::counter_target(g, item, 0).is_none() {
        return Ok(());
    }
    effects::draw_then_discard::<1, 1>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_SPELL], counter_then_draw_then_discard), ..oracle::DENY_ENTRY };
