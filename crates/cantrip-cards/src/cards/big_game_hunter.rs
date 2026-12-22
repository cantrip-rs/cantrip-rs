use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "When this creature enters, destroy target creature with power 4 or greater. It can't be regenerated.";

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target_no_regen, TEXT).targets(&[targets::CREATURE_WITH_POWER_4_OR_GREATER])],
    madness: Some(mana("{B}")),
    ..oracle::BIG_GAME_HUNTER
};
