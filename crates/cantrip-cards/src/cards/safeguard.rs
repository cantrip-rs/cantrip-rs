use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "{2}{W}: Prevent all combat damage that would be dealt by target creature this turn" (CR 615.1): the Horn of Deafening
/// shape without the tap, so it can be used again and again.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{W}"),
        prevention::all_combat_damage_dealt_by_target_this_turn,
        "{2}{W}: Prevent all combat damage that would be dealt by target creature this turn.",
    )
    .targets(&[targets::CREATURE])],
    granted_preventions: &[GrantedPreventionDef {
        text: "Prevent all combat damage that would be dealt by target creature this turn.",
        ..prevention::COMBAT_DAMAGE_DEALT_BY
    }],
    ..oracle::SAFEGUARD
};
