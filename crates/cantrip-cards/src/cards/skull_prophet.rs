use cantrip_api::*;
use cantrip_mechanics::effects::you_mill;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Green]), "{T}: Add {B} or {G}."),
        ability(TAP, you_mill::<2>, "{T}: Mill two cards."),
    ],
    ..oracle::SKULL_PROPHET
};
