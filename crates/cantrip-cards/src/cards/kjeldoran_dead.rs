use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::sacrifice_a_creature,
            "When this creature enters, sacrifice a creature.",
        ),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature."),
    ],
    ..oracle::KJELDORAN_DEAD
};
