use cantrip_api::*;
use cantrip_mechanics::{delayed, library, targets};
use cantrip_oracle as oracle;

/// "Target creatures and/or planeswalkers you control" (CR 115.1, 109.5).
fn creature_or_planeswalker_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_OR_PLANESWALKER.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// "Return each of them to the battlefield under its owner's control. Each of them enters with an additional +1/+1 counter on
/// it if it's a creature and an additional loyalty counter on it if it's a planeswalker." (CR 110.2a, 614.1c, 614.12, 101.4):
/// those still the cards they were in exile enter together, each judged as it enters (the ruling).
fn return_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let entering: Vec<(ObjectId, PlayerId, bool)> =
        library::still_exiled(g, g.event_objects(item)).into_iter().map(|card| (card, g.obj(card).owner, false)).collect();
    let counters = CountersIf {
        amount: 1,
        parts: &[
            (CounterKind::PlusOne, EnteringIs::Type(CardType::Creature)),
            (CounterKind::Loyalty, EnteringIs::Type(CardType::Planeswalker)),
        ],
    };
    g.put_all_onto_battlefield_with_counters_if(item, &entering, counters)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_or_planeswalker_you_control).between(0, TargetSpec::ANY_NUMBER)], delayed::exile_targets_then_return_at_next_end_step_0),
    delayed: &[delayed_trigger(return_them, "At the beginning of the next end step, return each of them to the battlefield under its owner's control. Each of them enters with an additional +1/+1 counter on it if it's a creature and an additional loyalty counter on it if it's a planeswalker.")],
    ..oracle::SEMESTERS_END
};
