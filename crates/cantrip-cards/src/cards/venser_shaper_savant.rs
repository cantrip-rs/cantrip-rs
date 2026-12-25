use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::return_first_target_spell_or_permanent_to_hand,
        "When Venser enters, return target spell or permanent to its owner's hand.",
    )
    .targets(&[targets::SPELL_OR_PERMANENT])],
    ..oracle::VENSER_SHAPER_SAVANT
};
