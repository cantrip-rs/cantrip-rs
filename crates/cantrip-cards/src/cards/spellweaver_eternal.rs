use cantrip_api::*;
use cantrip_mechanics::{afflict, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        afflict::trigger::<2>("Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)"),
    ],
    ..oracle::SPELLWEAVER_ETERNAL
};
