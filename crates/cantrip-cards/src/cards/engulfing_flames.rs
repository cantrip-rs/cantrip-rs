use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, regenerate, targets};
use cantrip_oracle as oracle;

/// "Engulfing Flames deals 1 damage to target creature. It can't be regenerated this turn." The second sentence
/// modifies the first (CR 608.2c), so it is in place as the damage is dealt (CR 701.19c).
fn damage_it_cant_be_regenerated(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target_creature_cant_be_regenerated(g, item)?;
    effects::damage_first_target::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_it_cant_be_regenerated),
    ways: &[flashback::way(cost("{3}{R}"), "Flashback {3}{R}")],
    ..oracle::ENGULFING_FLAMES
};
