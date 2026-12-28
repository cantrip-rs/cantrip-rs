use cantrip_api::*;
use cantrip_mechanics::{lands, mana, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, lands::return_a_land, "When this land enters, return a land you control to its owner's hand."),
        mana_ability(TAP, add_n(Mana::C, 2), "{T}: Add {C}{C}."),
    ],
    ..oracle::GUILDLESS_COMMONS
};
