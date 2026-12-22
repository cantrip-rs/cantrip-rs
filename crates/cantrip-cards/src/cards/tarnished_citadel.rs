use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(TAP, add_any_color(1).by(mana::add_chosen_and_hurt::<3>), "{T}: Add one mana of any color. This land deals 3 damage to you."),
    ],
    ..oracle::TARNISHED_CITADEL
};
