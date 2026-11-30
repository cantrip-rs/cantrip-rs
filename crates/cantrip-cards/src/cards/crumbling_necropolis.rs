use cantrip_api::*;
use cantrip_mechanics::mana::enters_tapped;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{T}: Add {U}, {B}, or {R}." A mana ability (CR 605.1a); the color is chosen as it is activated.
    abilities: &[mana_ability(TAP, add_one_of(&[Color::Blue, Color::Black, Color::Red]), "{T}: Add {U}, {B}, or {R}.")],
    // "This land enters tapped." (CR 614.1d)
    enters: Some(enters_tapped),
    ..oracle::CRUMBLING_NECROPOLIS
};
