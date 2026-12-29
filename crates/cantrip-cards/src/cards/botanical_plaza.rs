use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d) and "{2}{G}{W}, {T}, Sacrifice this land: Draw a card." The sacrifice-draw ability is
/// the shared `sacrifice_to_draw` with this land's own cost (Fiery Islet pays {1} the same way).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::White]), "{T}: Add {G} or {W}."),
        lands::sacrifice_to_draw(cost("{2}{G}{W}, {T}"), "{2}{G}{W}, {T}, Sacrifice this land: Draw a card."),
    ],
    ..oracle::BOTANICAL_PLAZA
};
