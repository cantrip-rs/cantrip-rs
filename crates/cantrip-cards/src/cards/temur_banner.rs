use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue, Color::Red]), "{T}: Add {G}, {U}, or {R}."),
        lands::sacrifice_to_draw(cost("{G}{U}{R}, {T}"), "{G}{U}{R}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::TEMUR_BANNER
};
