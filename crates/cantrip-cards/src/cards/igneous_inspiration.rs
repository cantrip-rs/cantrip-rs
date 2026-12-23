use cantrip_api::*;
use cantrip_mechanics::{effects, learn, targets};
use cantrip_oracle as oracle;

/// "Igneous Inspiration deals 3 damage to any target. Learn." (CR 120.3, 701.48a): the damage is dealt to the target if it is
/// still legal (CR 608.2b), then learn as its own sentence.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<3>(g, item)?;
    learn::learn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    ..oracle::IGNEOUS_INSPIRATION
};
