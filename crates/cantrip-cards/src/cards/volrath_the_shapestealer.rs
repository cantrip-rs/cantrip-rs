use cantrip_api::*;
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with a counter on it" (CR 115.1): a creature on the battlefield, whoever controls it, that has a counter of
/// any kind on it as the layers give it now (CR 122.1), judged as it is chosen and again as the ability resolves (CR 608.2b).
fn creature_with_a_counter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.obj(id).has_counters())
}

/// "{1}: Until your next turn, Volrath becomes a copy of target creature with a counter on it, except it's 7/5 and has this
/// ability." (CR 707.2, 707.9a, 707.9b, 611.2a): the copiable values of the target with the base size 7/5 and this ability added, lasting
/// until the controller's next turn (`Duration::UntilNextTurnOf`). Volrath keeps its own counters, which copying does not change
/// (CR 707.2), and its beginning-of-combat trigger goes while the copy lasts, as a copy's abilities are the copied object's.
fn become_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(creature).sized(7, 5).with_ability(item.ability);
    g.become_copy(item.object, item.object, values, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of combat on your turn, put a -1/-1 counter on up to one target creature." (CR 122.1a, 603.2):
        // nothing if the slot was left empty or the target is gone.
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            effects::minus_one_counters_on_target::<1>,
            "At the beginning of combat on your turn, put a -1/-1 counter on up to one target creature.",
        )
        .targets(&[targets::CREATURE.between(0, 1)]),
        ability(
            cost("{1}"),
            become_copy,
            "{1}: Until your next turn, Volrath becomes a copy of target creature with a counter on it, except it's 7/5 and it has this ability.",
        )
        .targets(&[target(creature_with_a_counter)]),
    ],
    ..oracle::VOLRATH_THE_SHAPESTEALER
};
