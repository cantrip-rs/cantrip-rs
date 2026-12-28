use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Remove an ice counter from this creature. Then if it has no ice counters on it, transform it." (CR 122.1, 608.2c,
/// 701.27g): one ability, so only this one transforms it - losing the last counter some other way does not (the ruling of
/// 2025-01-24). Nothing transforms once the creature has left the battlefield.
fn thaw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::remove_a_counter_from_this::<{ CounterKind::Ice as usize }>(g, item)?;
    g.end_sentence();
    if targets::permanent(g, item.object) && g.obj(item.object).counters(CounterKind::Ice) == 0 {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "Return all non-Horror creatures to their owners' hands" (CR 400.3, 101.4): every creature on the battlefield that is not a
/// Horror, whoever controls it, at once; a token that leaves ceases to exist. Horror is a word of this ability's text (CR 612.2).
fn return_the_non_horrors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let horror = g.words(item.object).subtype(Subtype::Horror);
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && !chars.has_subtype(horror)
        })
        .collect();
    g.return_to_hand(&creatures);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_TRANSFORMS,
        return_the_non_horrors,
        "When this creature transforms into Awoken Horror, return all non-Horror creatures to their owners' hands.",
    )],
    ..oracle::AWOKEN_HORROR
};

/// Defender is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters::<{ CounterKind::Ice as usize }, 4>),
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        thaw,
        "Whenever you cast an instant or sorcery spell, remove an ice counter from this creature. Then if it has no ice counters on it, transform it.",
    )],
    back: Some(&BACK),
    ..oracle::THING_IN_THE_ICE
};
