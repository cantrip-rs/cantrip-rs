use cantrip_api::*;
use cantrip_mechanics::{lands, tokens};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];

pub static CARD: CardDef = CardDef {
    enters: Some(lands::enters_if_you_sacrifice_a::<{ lands::sub(Subtype::Plains) }>),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(cost("{1}{W}, {T}"), tokens::create_soldiers::<1>, "{1}{W}, {T}: Create a 1/1 white Soldier creature token."),
    ],
    ..oracle::KJELDORAN_OUTPOST
};
