use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{W}").and(SACRIFICE_THIS), |g, item| effects::gain_life(g, item, 7), "{2}{W}, Sacrifice this enchantment: You gain 7 life."),
    ],
    ..oracle::FONT_OF_VIGOR
};
