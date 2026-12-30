use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on this creature. It gains indestructible until end of turn" (CR 122.1, 702.12b, 611.2a): both happen as
/// the ability resolves (CR 608.2c) to the creature the ability is on. The Trafficker may itself be the artifact sacrificed
/// (CR 701.21a) if an effect has made it one; then neither happens to anything.
fn counter_then_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    effects::this_gains_indestructible(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::artifact)),
        counter_then_indestructible,
        "{1}, Sacrifice an artifact: Put a +1/+1 counter on this creature. It gains indestructible until end of turn.",
    )],
    ..oracle::SYNDICATE_TRAFFICKER
};
