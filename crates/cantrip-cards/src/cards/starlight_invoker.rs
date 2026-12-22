use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{7}{W}"), |g, item| effects::gain_life(g, item, 5), "{7}{W}: You gain 5 life."),
    ],
    ..oracle::STARLIGHT_INVOKER
};
