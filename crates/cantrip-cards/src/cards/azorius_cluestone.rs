use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Blue]), "{T}: Add {W} or {U}."),
        lands::sacrifice_to_draw(cost("{W}{U}, {T}"), "{W}{U}, {T}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::AZORIUS_CLUESTONE
};
