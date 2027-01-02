use cantrip_api::*;
use cantrip_mechanics::{counters, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Put a hexproof counter on target creature. Then move any number of counters from among creatures you control onto that creature." (CR
/// 122.5, 608.2c-d): counters of any kinds, from any number of the creatures; none can be moved from a creature onto itself.
fn slip_away(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Hexproof, 1);
    g.end_sentence();
    let from: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != creature && g.chars(id).is(CardType::Creature)).collect();
    counters::move_any_number_onto(g, item, &from, creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        slip_away,
        "When this creature enters, put a hexproof counter on target creature. Then move any number of counters from among creatures you control onto that creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SLIPPERY_BOGBONDER
};
