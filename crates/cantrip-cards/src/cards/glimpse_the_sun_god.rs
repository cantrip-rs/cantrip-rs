use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap X target creatures. Scry 1." (CR 608.2b, 701.26a, 701.22a): each target still legal as this resolves is tapped, then the
/// controller scries 1.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_targets(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.counted()], effect),
    ..oracle::GLIMPSE_THE_SUN_GOD
};
