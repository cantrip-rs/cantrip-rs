use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Status: "Target creature gets +1/+1 and gains deathtouch until end of turn."
pub static STATUS: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_deathtouch::<1, 1>),
    ..oracle::STATUS
};

/// Statue: "Destroy target artifact, creature, or enchantment." Any one of the three, not only an opponent's (CR 115.1).
pub static STATUE: CardDef = CardDef {
    spell: spell(&[target(targets::artifact_creature_or_enchantment_filter)], effects::destroy_first_target),
    ..oracle::STATUE
};

pub static CARD: CardDef = CardDef { split: Some((&STATUS, &STATUE)), ..oracle::STATUS_STATUE };

pub static EXTRA: &[&CardDef] = &[&STATUS, &STATUE];
