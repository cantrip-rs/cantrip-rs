use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Integrity: "Target creature gets +2/+2 until end of turn."
pub static INTEGRITY: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets::<2, 2>),
    ..oracle::INTEGRITY
};

/// Intervention: "Intervention deals 3 damage to any target and you gain 3 life."
pub static INTERVENTION: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_target_and_gain_life(g, item, 3, 3)),
    ..oracle::INTERVENTION
};

pub static CARD: CardDef = CardDef { split: Some((&INTEGRITY, &INTERVENTION)), ..oracle::INTEGRITY_INTERVENTION };

pub static EXTRA: &[&CardDef] = &[&INTEGRITY, &INTERVENTION];
