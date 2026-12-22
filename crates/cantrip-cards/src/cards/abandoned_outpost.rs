use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        mana_ability(TAP.and(SACRIFICE_THIS), add_any_color(1), "{T}, Sacrifice this land: Add one mana of any color."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::ABANDONED_OUTPOST
};
