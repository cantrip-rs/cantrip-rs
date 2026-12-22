use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(SACRIFICE_THIS), |g, item| effects::gain_life(g, item, 5), "{W}, Sacrifice this artifact: You gain 5 life."),
        ability(cost("{1}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{1}, Sacrifice this artifact: Draw a card."),
    ],
    ..oracle::SUNBEAM_SPELLBOMB
};
