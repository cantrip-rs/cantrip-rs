use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Put a -1/-1 counter on target creature. Then if that creature's toughness is 1 or greater, regenerate it."
/// (CR 701.21a, 122.1a, 701.19a): the sacrifice is the cost, so this creature is gone before the ability resolves. The toughness is read
/// after the counter is put on; a creature whose toughness drops to 0 dies to state-based actions and is not regenerated.
fn put_a_minus_one_counter_then_regenerate_it_if_it_survives(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::minus_one_counters_on_target::<1>(g, item)?;
    g.end_sentence();
    if g.chars(creature).toughness.unwrap_or(0) >= 1 {
        regenerate::permanent(g, item.object, creature);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        put_a_minus_one_counter_then_regenerate_it_if_it_survives,
        "Sacrifice this creature: Put a -1/-1 counter on target creature. Then if that creature's toughness is 1 or greater, regenerate it.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::GORE_VASSAL
};
