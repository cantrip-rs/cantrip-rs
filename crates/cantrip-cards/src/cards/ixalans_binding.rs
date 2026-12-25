use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, statics, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])],
    spell_rules: &[statics::opponents_cant_cast_spells_named_as_exiled_card],
    ..oracle::IXALANS_BINDING
};
