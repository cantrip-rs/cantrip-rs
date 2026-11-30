use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_one_of(&[Color::Black, Color::Green]),
            "{T}: Add {B} or {G}.",
        ),
    ],
    // Asked whether to reveal even with no Swamp or Forest card in hand: being asked must not tell the other players
    // what the hand holds (CR 400.2).
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Swamp) }, { lands::sub(Subtype::Forest) }>),
    ..oracle::NECROBLOSSOM_SNARL
};
