use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Blue, Color::Red, Color::White]), "{T}: Add {U}, {R}, or {W}."),
        lands::sacrifice_to_draw(cost("{U}{R}{W}, {T}"), "{U}{R}{W}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::JESKAI_BANNER
};
