use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Counter target noncreature spell." (CR 701.6a, 115.1). The spell is countered only while it is still a legal target
/// (CR 608.2b): a creature spell is not a legal target at all, so it can't be aimed at.
pub static PSIONIC_PULSE: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effects::counter_first_target),
    ..oracle::PSIONIC_PULSE
};

/// "Whenever this creature attacks or blocks, scry 2." (CR 603.2, 701.22a). Each attack or block is its own trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_OR_BLOCKS,
        effects::scry_two,
        "Whenever this creature attacks or blocks, scry 2.",
    )],
    adventure: Some(&PSIONIC_PULSE),
    ..oracle::SAPPHIRE_DRAGON
};

pub static EXTRA: &[&CardDef] = &[&PSIONIC_PULSE];
