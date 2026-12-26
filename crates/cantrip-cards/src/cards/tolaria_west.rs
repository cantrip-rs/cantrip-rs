use cantrip_api::*;
use cantrip_mechanics::{mana::enters_tapped, transmute::transmute};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        transmute(
            mana("{1}{U}{U}"),
            "Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with mana value 0, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)",
        ),
    ],
    ..oracle::TOLARIA_WEST
};
