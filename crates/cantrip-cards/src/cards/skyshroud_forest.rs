use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue]).by(mana::add_chosen_and_hurt::<1>), "{T}: Add {G} or {U}. This land deals 1 damage to you."),
    ],
    enters: Some(mana::enters_tapped),
    ..oracle::SKYSHROUD_FOREST
};
