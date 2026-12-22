use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Up to one target creature gets -2/-2 until end of turn." then "Amass Zombies 2." (CR 115.1, 608.2b, 701.47a): with no creature
/// chosen the spell resolves and amasses; with the one chosen creature illegal the spell has no legal target and does nothing.
fn shrink_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-2, -2>(g, item)?;
    amass_zombies::<2>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.optional()], shrink_then_amass),
    ..oracle::BLEEDING_EDGE
};
