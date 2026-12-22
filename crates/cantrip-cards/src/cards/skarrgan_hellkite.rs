use cantrip_api::*;
use cantrip_mechanics::{effects, targets, this_has_a_plus_one_counter};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{R}"), effects::damage_divided_among_targets, "{3}{R}: This creature deals 2 damage divided as you choose among one or two targets. Activate only if this creature has a +1/+1 counter on it.")
        .targets(&[targets::ANY.between(1, 2)])
        .divide(Divide { total: 2, reads: None })
        .condition(this_has_a_plus_one_counter)],
    ..oracle::SKARRGAN_HELLKITE
};
