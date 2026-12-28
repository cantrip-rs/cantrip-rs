use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a number of ember counters on this creature equal to the amount of mana spent to cast that spell. Then if this creature has
/// seven or more ember counters on it, remove them and transform this creature." (CR 601.2h, 122.1, 608.2c): the mana really paid,
/// 0 for a spell cast without paying, known of a spell that has left the stack.
fn embers_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let egg = item.object;
    let spent = g.obj(spell).spent.total();
    g.add_counters(egg, CounterKind::Ember, spent as i32);
    let embers = g.obj(egg).counters(CounterKind::Ember);
    if embers >= 7 {
        g.remove_counters(egg, CounterKind::Ember, embers);
        g.transform_by(egg, item)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::damage_first_target::<2>,
        "Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::ASHMOUTH_DRAGON
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        embers_then_transform,
        "Whenever you cast an instant or sorcery spell, put a number of ember counters on this creature equal to the amount of mana spent to cast that spell. Then if this creature has seven or more ember counters on it, remove them and transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::SMOLDERING_EGG
};
