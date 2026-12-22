use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{3}{U}"), effects::untap_self, "{3}{U}: Untap this creature."),
    ],
    ..oracle::BLIZZARD_ELEMENTAL
};
