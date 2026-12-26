use cantrip_api::*;
use cantrip_mechanics::{monstrosity, statics};
use cantrip_oracle as oracle;

const TEXT: &str = "{3}{B}{B}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{B}{B}"), monstrosity::monstrosity_of_this::<3>, TEXT)],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_while_monstrous,
        statics::have_menace,
        "As long as this creature is monstrous, it has menace. (It can't be blocked except by two or more creatures.)",
    )],
    ..oracle::SINUOUS_VERMIN
};
