use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Black, Color::Green, Color::Blue]), "{T}: Add {B}, {G}, or {U}."),
        lands::sacrifice_to_draw(cost("{B}{G}{U}, {T}"), "{B}{G}{U}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::SULTAI_BANNER
};
