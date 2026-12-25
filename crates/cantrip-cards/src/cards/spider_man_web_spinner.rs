use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// Double strike and haste are keywords read from the card's characteristics; only the attack trigger is written here.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        effects::first_target_cant_block_this_turn,
        "Whenever Spider-Man attacks, target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SPIDER_MAN_WEB_SPINNER
};
