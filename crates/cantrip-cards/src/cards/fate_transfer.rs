use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Move all counters from target creature onto another target creature" (CR 122.5): every kind of counter on the first moves
/// onto the second, each kind keeping its number. If either target is illegal by now, nothing moves (CR 608.2b).
fn move_all_counters_onto_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(from), Some(onto)) = (targets::object(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    g.move_all_counters(from, onto);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE, targets::CREATURE_OTHER_THAN_THOSE_CHOSEN], move_all_counters_onto_another_creature),
    ..oracle::FATE_TRANSFER
};
