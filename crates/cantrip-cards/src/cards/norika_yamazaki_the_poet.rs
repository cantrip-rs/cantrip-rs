use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::SAMURAI_OR_WARRIOR_YOU_CONTROL_ATTACKS_ALONE,
        effects::may_cast_first_target_this_turn,
        "Whenever a Samurai or Warrior you control attacks alone, you may cast target enchantment card from your graveyard this turn.",
    )
    .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::NORIKA_YAMAZAKI_THE_POET
};
