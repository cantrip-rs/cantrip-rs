use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{5}{U}").and(TAP).and(SACRIFICE_THIS),
            |g, item| effects::draw(g, item, 2),
            "{5}{U}, {T}, Sacrifice this land: Draw two cards.",
        ),
    ],
    ..oracle::BLIGHTED_CATARACT
};
