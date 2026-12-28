use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}, {T}: Each player draws a card." (CR 121.1, 121.2c): every player in the game, in turn order from the active player.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}, {T}"), effects::each_player_draws::<1>, "{2}, {T}: Each player draws a card."),
    ],
    ..oracle::MIKOKORO_CENTER_OF_THE_SEA
};
