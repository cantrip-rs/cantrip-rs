use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_one_of(&[Color::Green, Color::Blue]), "{T}: Add {G} or {U}."),
        ability(cost("{G/U}{G/U}{G/U}{G/U}, {T}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 2), "{G/U}{G/U}{G/U}{G/U}, {T}, Sacrifice this artifact: Draw two cards."),
    ],
    ..oracle::SIMIC_LOCKET
};
