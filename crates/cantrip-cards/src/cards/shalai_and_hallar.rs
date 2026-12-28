use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Shalai and Hallar deals that much damage to target opponent": as many as were put on that creature.
fn that_much_to_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        g.damage(item.object, Target::Player(opponent), item.data[0]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::COUNTERS, triggers::plus_one_counters_put_on_a_creature_you_control),
        that_much_to_target_opponent,
        "Whenever one or more +1/+1 counters are put on a creature you control, Shalai and Hallar deals that much damage to target opponent.",
    )
    .sums_per_subject()
    .targets(&[targets::OPPONENT])],
    ..oracle::SHALAI_AND_HALLAR
};
