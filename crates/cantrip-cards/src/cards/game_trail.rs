use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_one_of(&[Color::Red, Color::Green]),
            "{T}: Add {R} or {G}.",
        ),
    ],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Mountain) }, { lands::sub(Subtype::Forest) }>),
    ..oracle::GAME_TRAIL
};
