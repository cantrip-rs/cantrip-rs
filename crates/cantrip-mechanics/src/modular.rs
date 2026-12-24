//! Modular (CR 702.43a), a static ability and a triggered ability: "Modular N" means "This permanent enters with N +1/+1
//! counters on it" and "When this permanent is put into a graveyard from the battlefield, you may put a +1/+1 counter on
//! target artifact creature for each +1/+1 counter on this permanent." Each instance works separately (CR 702.43b). Arcbound
//! Wanderer prints "Modular-Sunburst" (CR 702.44c): the number of counters is `sunburst::enters`'s, the trigger the same.
//!
//! A card with modular N enters through `enters::<N>` and lists `TRIGGER` among its `abilities` (or `trigger(text)`, where its
//! reminder text doesn't say "dies": Power Depot, a land). The counters moved are the ones the permanent last had (CR 603.10a,
//! 608.2h). `has_modular` answers "with modular" (Arcbound Overseer), and `is_putting_counters` "if a modular triggered ability
//! would put" (Zabaz, the Glimmerwasp).

use crate::effects::{self, ask_may};
use crate::targets;
use crate::triggers::THIS_DIES;
use cantrip_api::*;

const ASK: Question = Question::new(
    "Modular",
    "put its +1/+1 counters on the artifact creature?",
    "Modular: one +1/+1 counter for each it had",
    "Put the counters",
    "Don't",
);

/// "This permanent enters with N +1/+1 counters on it" (CR 702.43a, 614.1c): the static half of modular N.
pub fn enters<const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    effects::enters_with_plus_one_counters::<N>(g, entering)
}

/// A +1/+1 counter on the target for each one the permanent had as it last was on the battlefield (CR 603.10a). With no legal
/// target or no counter there is nothing to choose, so nothing is asked (CR 608.2d).
fn move_the_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_some()
        && g.obj(item.object).counters(CounterKind::PlusOne) > 0
        && ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))?
    {
        return effects::put_its_counters_of_kind_on_target::<{ CounterKind::PlusOne as usize }>(g, item);
    }
    Ok(())
}

/// The triggered half of modular, with the card's own reminder text. It triggers for any permanent, a creature or not.
pub const fn trigger(text: &'static str) -> AbilityDef {
    triggered(THIS_DIES, move_the_counters, text).targets(&[targets::ARTIFACT_CREATURE]).modular()
}

pub const TRIGGER: AbilityDef =
    trigger("Modular (When this creature dies, you may put its +1/+1 counters on target artifact creature.)");

/// Whether the permanent has modular now (CR 702.43a), printed or given, and has not lost it: every modular ability, modular-sunburst
/// (CR 702.44c) too, has the triggered half.
pub fn has_modular(q: &dyn Query, permanent: ObjectId) -> bool {
    q.chars(permanent).abilities().any(|a| q.triggered_ability(a).is_some_and(|t| t.modular))
}

/// "If a modular triggered ability would put ..." (CR 614.1a, 702.43a): whether the instructions being carried out as the event
/// would happen (`Query::instructing`) are a modular triggered ability's, whoever controls it.
pub fn is_putting_counters(q: &dyn Query) -> bool {
    q.instructing()
        .is_some_and(|item| item.kind == StackKind::Triggered && q.triggered_ability(item.ability).is_some_and(|t| t.modular))
}
