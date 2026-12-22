use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target spell that targets only a single creature" (CR 115.1): a spell that targets one creature several times over counts
/// (the ruling, 2021-03-19); one with any other target does not.
fn spell_that_targets_only_a_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(spell) = t else { return false };
    targets::spell_targeting_only_one_object(q, spell).is_some_and(|(_, object)| targets::creature_filter(q, asker, Target::Object(object)))
}

/// "Change the target of [that spell] to this creature" (CR 115.7a): every one of its targets, where it names the one creature
/// several times (the ruling, 2021-03-19), one after another; each only if this creature is a legal target there. A spell no
/// longer on the stack is no legal target of this ability, which then changes nothing (CR 608.2b).
fn change_the_target_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    let Some((announced, _)) = targets::spell_targeting_only_one_object(g, spell) else { return Ok(()) };
    for _ in 0..g.state().targets(announced).len() {
        g.change_a_target_to(Target::Object(spell), item.object, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    madness: Some(mana("{2}{B}")),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        change_the_target_to_this,
        "When this creature enters, change the target of target spell that targets only a single creature to this creature.",
    )
    .targets(&[target(spell_that_targets_only_a_creature)])],
    ..oracle::MUCK_DRUBB
};
