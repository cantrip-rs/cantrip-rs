use cantrip_api::*;
use cantrip_mechanics::{monstrosity, statics};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{X}{G}{G}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{G}{G}{G}"), monstrosity::monstrosity_x_of_this, MONSTROSITY)],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_trample,
        "As long as this creature is monstrous, it has trample.",
    )],
    ..oracle::DOMESTICATED_HYDRA
};
