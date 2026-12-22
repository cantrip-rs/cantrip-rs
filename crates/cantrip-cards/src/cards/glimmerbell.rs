use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{1}{U}"), effects::untap_self, "{1}{U}: Untap this creature."),
    ],
    ..oracle::GLIMMERBELL
};
