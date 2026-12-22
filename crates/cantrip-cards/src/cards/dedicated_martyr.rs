use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(SACRIFICE_THIS), |g, item| effects::gain_life(g, item, 3), "{W}, Sacrifice this creature: You gain 3 life."),
    ],
    ..oracle::DEDICATED_MARTYR
};
