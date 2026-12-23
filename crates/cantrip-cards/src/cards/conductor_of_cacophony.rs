use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "It deals 1 damage to each other creature and each player" (CR 120.3): the source is excluded from the creatures, all damage is dealt
/// at once, and the players take it too.
fn one_damage_to_each_other_creature_and_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    effects::damage_each_creature_where_and_each_player(g, item, 1, move |_, c| c != source);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<2>),
    abilities: &[ability(
        cost("{B}").and(remove_counters(CounterKind::PlusOne, 1)),
        one_damage_to_each_other_creature_and_each_player,
        "{B}, Remove a +1/+1 counter from this creature: It deals 1 damage to each other creature and each player.",
    )],
    ..oracle::CONDUCTOR_OF_CACOPHONY
};
