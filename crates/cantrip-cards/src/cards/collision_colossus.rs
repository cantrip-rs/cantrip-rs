use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Collision: "Collision deals 6 damage to target creature with flying."
pub static COLLISION: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], effects::damage_first_target::<6>),
    ..oracle::COLLISION
};

/// Colossus: "Target creature gets +4/+2 and gains trample until end of turn."
pub static COLOSSUS: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_trample::<4, 2>),
    ..oracle::COLOSSUS
};

pub static CARD: CardDef = CardDef { split: Some((&COLLISION, &COLOSSUS)), ..oracle::COLLISION_COLOSSUS };

pub static EXTRA: &[&CardDef] = &[&COLLISION, &COLOSSUS];
