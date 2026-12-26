use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}"), regenerate::this_effect, "{G}: Regenerate this creature."),
        ability(cost("{G}"), effects::untap_self, "{G}: Untap this creature. Activate only once each turn.")
            .once_each_turn(),
    ],
    ..oracle::LOCUST_SWARM
};
