use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "Orbital Plunge deals 6 damage to target creature. If excess damage was dealt this way, create a Lander token." Excess damage
/// is the damage beyond lethal damage, damage already marked on the creature counted (CR 120.10), judged by the damage procedure
/// after any replacement or prevention, on whatever the damage was really dealt to, a part of it dealt to something else
/// instead (CR 614.9) included; nothing is created when the creature is gone or the damage was prevented (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.damage_result(item.object, item.target(0), 6).excess() > 0 {
        tokens::create_lander(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::ORBITAL_PLUNGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::LANDER];
