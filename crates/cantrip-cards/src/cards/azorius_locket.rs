use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::White, Color::Blue]), "{T}: Add {W} or {U}."),
        ability(cost("{W/U}{W/U}{W/U}{W/U}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{W/U}{W/U}{W/U}{W/U}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::AZORIUS_LOCKET
};
