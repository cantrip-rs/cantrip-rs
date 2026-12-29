use cantrip_api::*;
use cantrip_mechanics::{mana, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        ability(
            cost("{3}{W}").and(SACRIFICE_THIS).and(TAP),
            tokens::create_two_soldiers,
            "{3}{W}, {T}, Sacrifice this land: Create two 1/1 white Soldier creature tokens.",
        ),
    ],
    ..oracle::MEMORIAL_TO_GLORY
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
