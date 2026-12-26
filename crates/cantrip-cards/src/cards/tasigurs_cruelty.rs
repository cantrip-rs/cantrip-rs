use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::each_opponent_discards_cards::<2>),
    ..oracle::TASIGURS_CRUELTY
};
