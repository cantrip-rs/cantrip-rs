use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_LEAVES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}").and(life(2)), effects::plus_one_counter_on_this, "{B}, Pay 2 life: Put a +1/+1 counter on this creature."),
        triggered(THIS_LEAVES, effects::draw_a_card_for_each_plus_one_counter_on_this, "When this creature leaves the battlefield, draw a card for each +1/+1 counter on it."),
    ],
    ..oracle::BLOODTRACKER
};
