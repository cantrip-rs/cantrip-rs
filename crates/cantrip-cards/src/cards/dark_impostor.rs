use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "Exile target creature and put a +1/+1 counter on this creature" (CR 607.2a): the card is exiled with this creature, linked with "all
/// creature cards exiled with it". If the target has become illegal nothing happens, no counter either (CR 608.2b).
fn exile_target_creature_and_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_first_target_with_this(g, item)?;
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}{B}{B}"), exile_target_creature_and_grow, "{4}{B}{B}: Exile target creature and put a +1/+1 counter on this creature.")
        .targets(&[targets::CREATURE])],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        statics::has_activated_abilities_of_creature_cards_exiled_with_it,
        "This creature has all activated abilities of all creature cards exiled with it.",
    )],
    ..oracle::DARK_IMPOSTOR
};
