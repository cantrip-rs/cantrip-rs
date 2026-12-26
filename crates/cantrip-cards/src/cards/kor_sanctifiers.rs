use cantrip_api::*;
use cantrip_mechanics::{effects, kicker, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{W}")),
    abilities: &[triggered(THIS_ENTERS, effects::destroy_first_target, "When this creature enters, if it was kicked, destroy target artifact or enchantment.")
        .targets(&[targets::ARTIFACT_OR_ENCHANTMENT])
        .condition(kicker::was_kicked)],
    ..oracle::KOR_SANCTIFIERS
};
