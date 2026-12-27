use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Rage of Purphoros deals 4 damage to target creature. It can't be regenerated this turn. Scry 1." The regeneration ban is set
/// before the damage, so a shield standing ready does not save the creature (CR 701.19c). The scry happens as the spell resolves.
fn damage_no_regen_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target_creature_cant_be_regenerated(g, item)?;
    effects::damage_first_target::<4>(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_no_regen_then_scry),
    ..oracle::RAGE_OF_PURPHOROS
};
