use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, you may return target enchantment card from your graveyard to the battlefield": the same effect and target as
/// Silent Sentinel's attack trigger and Starfield of Nyx's upkeep trigger, on the dies trigger of Abu Ja'far (CR 603.10a: the card has
/// left the battlefield when the trigger is put on the stack, so its own graveyard is the one searched).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::may_return_first_target_to_battlefield,
        "When this creature dies, you may return target enchantment card from your graveyard to the battlefield.",
    )
    .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::ARCHON_OF_FALLING_STARS
};
