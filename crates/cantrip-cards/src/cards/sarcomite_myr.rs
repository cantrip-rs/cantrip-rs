use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::effects::this_gains_flying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}"), this_gains_flying, "{2}: This creature gains flying until end of turn."),
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this creature: Draw a card."),
    ],
    ..oracle::SARCOMITE_MYR
};
