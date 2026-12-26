use cantrip_api::*;
use cantrip_mechanics::{monstrosity, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "{6}{U}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{6}{U}"), monstrosity::monstrosity_of_this::<4>, TEXT)],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_hexproof,
        "As long as this creature is monstrous, it has hexproof. (It can't be the target of spells or abilities your opponents control.)",
    )],
    ..oracle::SKITTERING_CRUSTACEAN
};
