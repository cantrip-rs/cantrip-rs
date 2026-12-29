use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_oracle as oracle;

/// "{2}, {T}: Put a +1/+1 counter on this creature." (CR 602.1, 122.1a): the same ability as Chronomaton with {2} in place of {1}.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}, {T}"), plus_one_counter_on_this, "{2}, {T}: Put a +1/+1 counter on this creature.")],
    ..oracle::ENERGIZER
};
