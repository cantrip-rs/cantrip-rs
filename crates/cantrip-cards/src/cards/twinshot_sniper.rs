use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The channel ability is activated from the hand, discarding this card being part of its cost (CR 602.2b, 118.3), so it
/// needs a target before the card can go.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::damage_first_target::<2>, "When this creature enters, it deals 2 damage to any target.")
            .targets(&[targets::ANY]),
        ability(cost("{1}{R}").and(DISCARD_THIS), effects::damage_first_target::<2>, "Channel \u{2014} {1}{R}, Discard this card: It deals 2 damage to any target.")
            .from(ZoneKind::Hand)
            .targets(&[targets::ANY]),
    ],
    ..oracle::TWINSHOT_SNIPER
};
