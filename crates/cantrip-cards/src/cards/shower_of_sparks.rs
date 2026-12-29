use cantrip_api::*;
use cantrip_mechanics::{damage_each_target, targets};
use cantrip_oracle as oracle;

/// "Shower of Sparks deals 1 damage to target creature and 1 damage to target player or planeswalker." (CR 120.3, 608.2b): one
/// damage event for the targets still legal.
fn one_damage_to_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::PLAYER_OR_PLANESWALKER], one_damage_to_each_target),
    ..oracle::SHOWER_OF_SPARKS
};
