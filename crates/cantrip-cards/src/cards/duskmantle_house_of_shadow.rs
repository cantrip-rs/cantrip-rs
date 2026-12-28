use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add {C}." is printed on the land itself; it is not a basic land type's ability. "{U}{B}, {T}: Target player
/// mills a card." (CR 602.2, 701.17a, 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{U}{B}").and(TAP), effects::target_player_mills::<1>, "{U}{B}, {T}: Target player mills a card.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::DUSKMANTLE_HOUSE_OF_SHADOW
};
