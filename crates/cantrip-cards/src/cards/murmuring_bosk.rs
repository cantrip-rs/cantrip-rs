use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "As this land enters, you may reveal a Treefolk card from your hand. If you don't, this land enters tapped. {T}: Add {W} or
/// {B}. This land deals 1 damage to you." (CR 614.1d, 701.20a, 605.1a). "{T}: Add {G}" is the Forest type's own (CR 305.6).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_one_of(&[Color::White, Color::Black]).by(mana::add_chosen_and_hurt::<1>),
        "{T}: Add {W} or {B}. This land deals 1 damage to you.",
    )],
    enters: Some(lands::enters_tapped_unless_you_reveal::<{ lands::sub(Subtype::Treefolk) }, { lands::sub(Subtype::Treefolk) }>),
    ..oracle::MURMURING_BOSK
};
