use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {1}. Draw a card." (CR 118.12a, 121.1): the card is drawn only while the spell
/// was a legal target as this resolves.
fn counter_unless_pays_one_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cantrip_mechanics::counter_unless_pays(g, item, 0, generic(1))?.is_none() {
        return Ok(());
    }
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], counter_unless_pays_one_then_draw), ..oracle::RUNEBOGGLE };
