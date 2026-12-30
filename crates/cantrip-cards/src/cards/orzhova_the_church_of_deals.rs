use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Orzhova is a land with no basic land type (CR 205.3i), so its "{T}: Add {C}." is printed on it.
///
/// "{3}{W}{B}, {T}: Target player loses 1 life and you gain 1 life." (CR 119.3): any player, its controller
/// included. With its target illegal the ability does nothing (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}{W}{B}").and(TAP),
            effects::target_player_loses_n_life_you_gain_n::<1>,
            "{3}{W}{B}, {T}: Target player loses 1 life and you gain 1 life.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::ORZHOVA_THE_CHURCH_OF_DEALS
};
