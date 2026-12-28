use cantrip_api::*;
use cantrip_mechanics::triggers::{ward, YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Put a number of +1/+1 counters on each other creature you control equal to that creature's toughness" (CR 122.1,
/// 608.2h): each creature's toughness is read before any counter is put, and all of them go on at once (CR 101.4). A
/// toughness of 0 or less puts none (CR 107.1b).
fn counters_equal_to_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let puts: Vec<(ObjectId, CounterKind, i32)> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .map(|id| (id, CounterKind::PlusOne, g.chars(id).toughness.unwrap_or(0).max(0)))
        .collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            YOUR_UPKEEP,
            counters_equal_to_toughness,
            "At the beginning of your upkeep, put a number of +1/+1 counters on each other creature you control equal to that creature's toughness.",
        ),
    ],
    ..oracle::CANOPY_GARGANTUAN
};
