use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}"), cantrip_mechanics::effects::untap_self, "{U}: Untap this creature."),
    ],
    ..oracle::HORSESHOE_CRAB
};
