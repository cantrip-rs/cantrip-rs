use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOUR_END_STEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_END_STEP, effects::untap_targets, "At the beginning of your end step, untap target artifact.")
        .targets(&[targets::ARTIFACT])],
    ..oracle::VOLTAIC_SERVANT
};
