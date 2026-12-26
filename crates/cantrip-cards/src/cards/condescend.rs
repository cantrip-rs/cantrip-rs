use cantrip_api::*;
use cantrip_mechanics::{counter_unless_pays_x, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target spell unless its controller pays {X}. Scry 2." (CR 701.6a, 118.12a, 701.22a): the scry follows whether or not they
/// paid (ruling 2017-11-17).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_unless_pays_x(g, item, 0, item.x)?;
    effects::scry_two(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::CONDESCEND };
