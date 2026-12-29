use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::each_player_mills::<1>, "{T}: Each player mills a card.")],
    ..oracle::GHOULCALLERS_BELL
};
