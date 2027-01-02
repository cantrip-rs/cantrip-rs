use cantrip_api::*;
use cantrip_mechanics::{lands, mana};
use cantrip_oracle as oracle;

/// "This land enters tapped." (CR 614.1d), "{T}: Add {W} or {U}." and "{2}{W}{U}, {T}, Sacrifice this land: Draw a card." The
/// sacrifice-draw is the shared `sacrifice_to_draw` with this land's own cost.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Blue]), "{T}: Add {W} or {U}."),
        lands::sacrifice_to_draw(cost("{2}{W}{U}, {T}"), "{2}{W}{U}, {T}, Sacrifice this land: Draw a card."),
    ],
    ..oracle::SKYBRIDGE_TOWERS
};
