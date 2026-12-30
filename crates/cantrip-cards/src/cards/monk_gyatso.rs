use cantrip_api::*;
use cantrip_mechanics::{airbend_all, effects, targets};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "AirbendForMonkGyatso",
    "airbend that creature?",
    "It is exiled, and its owner may cast it for {2}",
    "Airbend it",
    "Don't",
);

/// "Whenever another creature you control becomes the target of a spell or ability" (CR 115.1, 603.2c): any player's spell or
/// ability; only a creature on the battlefield is one you control, and each one named is its own event.
fn another_creature_you_control_is_targeted(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(creature), .. }
            if *creature != me.source
                && q.is_on_battlefield(*creature)
                && q.controller(*creature) == me.controller
                && q.chars(*creature).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*creature))
        }
        _ => None,
    }
}

/// "You may airbend that creature" (CR 701.65a, 608.2d): asked only while it is still the permanent it was (CR 400.7).
fn may_airbend_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object().filter(|&creature| targets::permanent(g, creature)) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        airbend_all(g, item.controller, &[creature]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_TARGET, another_creature_you_control_is_targeted),
        may_airbend_it,
        "Whenever another creature you control becomes the target of a spell or ability, you may airbend that creature.",
    )],
    ..oracle::MONK_GYATSO
};
