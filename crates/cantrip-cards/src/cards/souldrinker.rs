use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_oracle as oracle;

/// "Pay 3 life: Put a +1/+1 counter on this creature." (CR 602.2, 118.3, 122.1a): the life is a cost, paid as the ability is
/// activated; it has no tap symbol, so it can be activated again at once.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(life(3), plus_one_counter_on_this, "Pay 3 life: Put a +1/+1 counter on this creature.")],
    ..oracle::SOULDRINKER
};
