use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(discard(1, targets::filters::creature), effects::plus_one_counter_on_this, "Discard a creature card: Put a +1/+1 counter on this creature."),
        ability(cost("{B}"), regenerate::this_effect, "{B}: Regenerate this creature."),
    ],
    ..oracle::LOTLETH_TROLL
};
