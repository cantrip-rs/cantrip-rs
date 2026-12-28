use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The card revealed stays in the hand (CR 701.20a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}"),
        effects::first_target_reveals_at_random_and_takes_its_mana_value,
        "{3}{R}: Target opponent reveals a card at random from their hand. This enchantment deals damage equal to that card's mana value to that player. Activate only as a sorcery.",
    )
    .targets(&[targets::OPPONENT])
    .sorcery_speed()],
    ..oracle::PLANESWALKERS_FURY
};
