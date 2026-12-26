use cantrip_api::*;
use cantrip_mechanics::{monstrosity, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "{3}{G}{W}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}{W}"), monstrosity::monstrosity_of_this::<1>, TEXT)],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_hexproof_and_indestructible,
        "As long as this creature is monstrous, it has hexproof and indestructible.",
    )],
    ..oracle::FLEECEMANE_LION
};
