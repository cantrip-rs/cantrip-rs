use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &lands::bounce_land(Mana::G, Mana::U, "{T}: Add {G}{U}."),
    ..oracle::SIMIC_GROWTH_CHAMBER
};
