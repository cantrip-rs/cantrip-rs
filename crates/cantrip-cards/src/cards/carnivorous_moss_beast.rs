use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{G}{G}"), effects::plus_one_counter_on_this, "{5}{G}{G}: Put a +1/+1 counter on this creature."),
    ],
    ..oracle::CARNIVOROUS_MOSS_BEAST
};
