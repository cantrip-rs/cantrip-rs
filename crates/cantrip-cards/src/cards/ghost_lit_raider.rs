use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{2}{R}, {T}: This creature deals 2 damage to target creature." (CR 602.1, 120.3): the tap ability is an activated
/// ability of the battlefield creature. "Channel — {3}{R}, Discard this card: It deals 4 damage to target creature." (CR 602.1):
/// the channel is an activated ability from the hand, not a spell.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{R}").and(TAP), effects::damage_first_target::<2>, "{2}{R}, {T}: This creature deals 2 damage to target creature.")
            .targets(&[targets::CREATURE]),
        ability(cost("{3}{R}").and(DISCARD_THIS), effects::damage_first_target::<4>, "Channel \u{2014} {3}{R}, Discard this card: It deals 4 damage to target creature.")
            .targets(&[targets::CREATURE])
            .from(ZoneKind::Hand),
    ],
    ..oracle::GHOST_LIT_RAIDER
};
