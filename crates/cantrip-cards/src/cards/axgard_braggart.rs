use cantrip_api::*;
use cantrip_mechanics::{boast, effects};
use cantrip_oracle as oracle;

/// "Untap this creature. Put a +1/+1 counter on it." (CR 701.26b, 122.1): the untap, then the counter, on one resolution.
fn untap_this_and_put_a_plus_one_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_self(g, item)?;
    effects::plus_one_counter_on_this(g, item)
}

/// "Boast — {1}{W}: Untap this creature. Put a +1/+1 counter on it." (Activate only if this creature attacked this turn and only
/// once each turn.) The timing is `boast::ability`.
pub static CARD: CardDef = CardDef {
    abilities: &[boast::ability(
        "Boast \u{2014} {1}{W}: Untap this creature. Put a +1/+1 counter on it. (Activate only if this creature attacked this turn and only once each turn.)",
        cost("{1}{W}"),
        &[],
        untap_this_and_put_a_plus_one_counter_on_it,
    )],
    ..oracle::AXGARD_BRAGGART
};
