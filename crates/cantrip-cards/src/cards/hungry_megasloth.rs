use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        effects::plus_one_counter_on_this,
        "{2}, {T}: Put a +1/+1 counter on this creature.",
    )],
    ..oracle::HUNGRY_MEGASLOTH
};
