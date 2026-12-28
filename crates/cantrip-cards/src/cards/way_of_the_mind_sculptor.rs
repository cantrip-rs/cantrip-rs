use cantrip_api::*;
use cantrip_mechanics::{effects, empower, triggers};
use cantrip_oracle as oracle;

/// "When Way of the Mind Sculptor enters, empower Jace 5."
fn empower_jace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    empower::jace(g, item.controller, item.object, 5)
}

/// "Whenever you activate a loyalty ability, if you removed two or more loyalty counters to activate it" (CR 606.4, 603.4):
/// the loyalty counters its cost took off the permanent, whatever the ability prints - an announced X, or a cost another
/// ability changed (CR 606.5, Carth the Lion: [-2] costs [-1]) - as the history says since the ability was put on the stack
/// (CR 602.2a), where it is as triggers are collected.
fn you_removed_two_or_more_loyalty_counters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let source = triggers::loyalty_ability_you_activated(q, me, event)?;
    let Event::AbilityActivated { ability, .. } = *event else { return None };
    let item = q.state().stack.iter().rev().find(|i| i.kind == StackKind::Activated && i.object == source && i.ability == ability)?;
    // `since` is the serial of the first event after it was put there, which may be the removal itself.
    let of_it = EventQuery::kind(EventMask::COUNTERS).object(source);
    let removed: i32 = (q.history().select(of_it))
        .filter(|r| r.serial >= item.since)
        .map(|r| match r.event {
            Event::CountersRemoved { kind: CounterKind::Loyalty, amount, .. } => amount,
            _ => 0,
        })
        .sum();
    if removed >= 2 { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, empower_jace, "When Way of the Mind Sculptor enters, empower Jace 5."),
        triggered(
            when_asked(EventMask::ABILITY_ACTIVATED, you_removed_two_or_more_loyalty_counters),
            |g, item| effects::draw(g, item, 1),
            "Whenever you activate a loyalty ability, if you removed two or more loyalty counters to activate it, draw a card.",
        ),
    ],
    ..oracle::WAY_OF_THE_MIND_SCULPTOR
};

pub static EXTRA: &[&CardDef] = &[&empower::JACE];
