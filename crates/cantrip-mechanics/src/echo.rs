//! Echo [cost] (CR 702.30a): "At the beginning of your upkeep, if this permanent came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay [cost]." Acridian, Citanul Centaurs, Cradle Guard,
//! Deepcavern Imp, Flamecore Elemental, Goblin Patrol, Goblin War Buggy, Herald of Serra, Pouncing Jaguar, Rakdos Headliner,
//! Shivan Raptor, Simian Grunts, Skizzik Surger, Uktabi Drake, Viashino Outrider, Vug Lizard and Winding Wurm print it. The
//! Urza block's cards have an echo cost equal to their mana cost (CR 702.30b), written on the card as any other.
//!
//! A card with echo lists `echo!(cost, text)` among its `abilities`, `cost` being the echo cost as a `Cost` (`cost("{1}{G}")`,
//! `discard(1)`, ...) and `text` the ability's text. A cost that is not mana and life alone says what it asks in words:
//! `echo!(cost, question, text)` with the `Question` that asks it (`DISCARD_A_CARD`, `SACRIFICE_TWO_LANDS`); a payment shown
//! as mana and life uses `PAY`.
//!
//! "Came under your control since the beginning of your last upkeep" is asked of the event history, as the ability triggers
//! (CR 603.4): the last time the permanent entered the battlefield or changed hands to its controller, against the last
//! upkeep that controller's began before this one. A permanent that came under your control during that upkeep or after it
//! counts, one that came under it before it does not, so a permanent that has been kept through one upkeep is not asked again.
//! As the ability resolves that is still so (CR 603.4), whatever has become of the permanent; see `resolve`.

use cantrip_api::*;

#[doc(hidden)]
pub use cantrip_api as api;

/// "Pay [cost], or sacrifice it" for an echo cost of mana and life: `{cost}` is that cost.
pub const PAY: Question =
    Question::new("Echo", "pay {cost}, or sacrifice {subject}?", "Echo: it came under your control since your last upkeep", "Pay {cost}", "Sacrifice it").no_default();

/// "Discard a card, or sacrifice it" (Deepcavern Imp, Rakdos Headliner).
pub const DISCARD_A_CARD: Question = Question::new(
    "EchoDiscard",
    "discard a card, or sacrifice {subject}?",
    "Echo: it came under your control since your last upkeep",
    "Discard a card",
    "Sacrifice it",
)
.no_default();

/// "Sacrifice two lands, or sacrifice it" (Skizzik Surger).
pub const SACRIFICE_TWO_LANDS: Question = Question::new(
    "EchoSacrifice",
    "sacrifice two lands, or sacrifice {subject}?",
    "Echo: it came under your control since your last upkeep",
    "Sacrifice two lands",
    "Sacrifice it",
)
.amount(2)
.no_default();

/// "You may pay {0} rather than pay the echo cost" (CR 118.9, Thick-Skinned Goblin): asked before the echo cost itself, which the
/// player who declines may still pay.
const PAY_NOTHING: Question = Question::new(
    "EchoFree",
    "pay {cost} rather than pay the echo cost of {subject}?",
    "Echo: it came under your control since your last upkeep",
    "Pay {cost}",
    "Don't pay {cost}",
)
.no_default();

/// Whether `permanent` came under `player`'s control since the beginning of the last upkeep of theirs there is in the
/// history (CR 702.30a): it entered the battlefield, or an effect gave it to them or gave it back, after that upkeep began;
/// with no upkeep of theirs yet, ever. The history is as it stood just before the event asked about (a trigger sees the
/// history before the event it matches), so the upkeep now beginning is not the last one.
fn came_under_control_since_last_upkeep(q: &dyn Query, permanent: ObjectId, player: PlayerId) -> bool {
    let history = q.history();
    let last_upkeep = history.select(EventQuery::kind(EventMask::STEP_BEGAN).step(Step::Upkeep).in_turn_of(player)).last();
    let arrivals = EventQuery::kind(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::CONTROL_CHANGED.0)).object(permanent);
    let arrivals = last_upkeep.map_or(arrivals, |upkeep| arrivals.after(upkeep.serial));
    history.select(arrivals).any(|r| {
        matches!(r.event, Event::ZoneChange { new, to, .. } if new == permanent && to.is(ZoneKind::Battlefield))
            || matches!(r.event, Event::ControlChanged { controller, .. } if controller == player)
    })
}

fn your_upkeep(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let controller = q.controller(source);
    match event {
        Event::StepBegan { step: Step::Upkeep } if q.state().turn.active == controller && came_under_control_since_last_upkeep(q, source, controller) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// The ability's resolution (CR 702.30a): its controller may pay `cost`, and sacrifices the permanent if they don't (CR 118.12a).
/// What the ability checks again as it resolves (CR 603.4) is that the permanent came under their control since their last upkeep,
/// which nothing since can undo: they may still pay when another player has taken it or it has left the battlefield, and
/// then not paying does nothing (CR 701.21a). `question` is what the payer is asked. A cost paid, {0} by saying so (CR 118.5), is told
/// (`Event::EchoPaid`), for `THIS_ECHO_COST_IS_PAID`. A static ability of a permanent of theirs may let them pay {0} rather than
/// it (`Game::echo_for_nothing`, CR 118.9), which is paying the echo cost: they choose as the ability resolves whether to
/// (Thick-Skinned Goblin's ruling), for a permanent they control then, or as it left the battlefield, and not for one taken.
pub fn resolve(g: &mut dyn Game, item: &StackItem, cost: Cost, question: &'static Question) -> Result<(), Suspend> {
    let this = item.object;
    let asker = g.item_asker(item, item.controller);
    let theirs = g.controller(this) == item.controller;
    let for_nothing = theirs && g.echo_for_nothing(item.controller) && g.may_pay(asker, this, Cost::NONE, &PAY_NOTHING)?;
    if for_nothing || g.may_pay(asker, this, cost, question)? {
        g.echo_paid(this, item.controller);
    } else {
        g.sacrifice(item.controller, &[this]);
    }
    Ok(())
}

fn this_echo_cost_is_paid(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::EchoPaid { permanent, .. } if *permanent == source => Fired::PLAIN,
        _ => None,
    }
}

/// "When this creature's echo cost is paid" (CR 603.2, 702.30a): whoever paid it. Shah of Naar Isle prints it.
pub const THIS_ECHO_COST_IS_PAID: Trigger = when(EventMask::ECHO_PAID, this_echo_cost_is_paid);

/// The triggered ability of echo, its effect `pay` being the card's `resolve` with its cost. Use `echo!`.
pub const fn ability(pay: Effect, text: &'static str) -> AbilityDef {
    triggered(when(EventMask::STEP_BEGAN, your_upkeep), pay, text)
}

/// Echo [cost] (CR 702.30a): `echo!(cost, text)` or `echo!(cost, question, text)`; see the module.
#[macro_export]
macro_rules! echo {
    ($cost:expr, $text:expr) => {
        $crate::echo!($cost, $crate::echo::PAY, $text)
    };
    ($cost:expr, $question:expr, $text:expr) => {{
        fn pay(g: &mut dyn $crate::echo::api::Game, item: &$crate::echo::api::StackItem) -> Result<(), $crate::echo::api::Suspend> {
            $crate::echo::resolve(g, item, $cost, &$question)
        }
        $crate::echo::ability(pay, $text)
    }};
}
