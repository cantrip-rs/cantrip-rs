use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Jagged Lightning deals 3 damage to each of two target creatures." One instance of the word "target", so the two are different
/// creatures (CR 115.3); one that has become an illegal target is left out (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(2, 2)], effect), ..oracle::JAGGED_LIGHTNING };
