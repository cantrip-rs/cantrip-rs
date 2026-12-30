use cantrip_api::*;
use cantrip_mechanics::{domain, effects, triggers::THIS_BECOMES_TAPPED};
use cantrip_oracle as oracle;

/// "Domain \u{2014} Whenever Zar Ojanen becomes tapped, put a +1/+1 counter on each creature you control with toughness less than the number
/// of basic land types among lands you control." (CR 603.2, 122.1, 608.2h): the count and the creatures are taken as the trigger resolves,
/// all counters at once. A permanent that is no creature has no toughness (CR 208.3).
fn counter_on_each_creature_with_toughness_below_types(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = domain::count(g, item.controller) as i32;
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).toughness.is_some_and(|t| t < n))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_BECOMES_TAPPED,
        counter_on_each_creature_with_toughness_below_types,
        "Domain \u{2014} Whenever Zar Ojanen becomes tapped, put a +1/+1 counter on each creature you control with toughness less than the number of basic land types among lands you control.",
    )],
    ..oracle::ZAR_OJANEN_SCION_OF_EFRAVA
};
