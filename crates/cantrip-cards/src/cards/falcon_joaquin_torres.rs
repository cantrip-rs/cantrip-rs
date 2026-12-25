use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on him and scry 1" (CR 122.1, 701.22a): one sentence, the counter first.
fn plus_one_counter_and_scry_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    effects::scry(g, item, 1)
}

/// "Whenever Falcon and at least two other creatures attack, put a +1/+1 counter on him and scry 1."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        plus_one_counter_and_scry_1,
        "Whenever Falcon and at least two other creatures attack, put a +1/+1 counter on him and scry 1.",
    )],
    ..oracle::FALCON_JOAQUIN_TORRES
};
