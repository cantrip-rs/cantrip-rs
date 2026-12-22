use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Bituminous Blast deals 4 damage to target creature." Cascade is the keyword's own trigger.
pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<4>),
    ..oracle::BITUMINOUS_BLAST
};
