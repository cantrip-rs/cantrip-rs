use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, targets, triggers};
use cantrip_oracle as oracle;

const TAKE_DAMAGE: Question = Question::new(
    "TakeDamage",
    "have Craig Boone deal damage to you equal to the number of quest counters on him?",
    "Otherwise the creature is dealt that damage",
    "Take the damage",
    "Let the creature take it",
);

/// "Put two quest counters on Craig Boone. When you do, ..." (CR 122.1, 603.12): the reflexive ability triggers once for every two
/// quest counters put on him this way (the ruling), so twice if they are doubled, and not at all if none can be put on him or he has
/// left the battlefield. Its target is chosen as it goes on the stack.
fn put_two_quest_counters_then_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.obj(item.object).counters(CounterKind::Quest);
    g.add_counters(item.object, CounterKind::Quest, 2);
    let put = g.obj(item.object).counters(CounterKind::Quest) - before;
    let this = g.card_id(&CARD);
    for _ in 0..put / 2 {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

/// "Craig Boone deals damage equal to the number of quest counters on it to up to one target creature unless that creature's
/// controller has Craig Boone deal that much damage to them." The target is checked as it resolves (CR 608.2b), and nothing
/// happens if none was chosen or it is no longer there. The damage is the number of quest counters on him as it resolves,
/// or as he last was if he has left the battlefield (CR 608.2h, 113.7a). The creature's controller chooses: if they have him deal it
/// to them, the creature is not dealt it.
fn damage_unless_controller_takes_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = g.obj(item.object).counters(CounterKind::Quest).max(0) as u32;
    let controller = g.controller(creature);
    if effects::ask_may(g, controller, item.object, Purpose::Ask(&TAKE_DAMAGE))? {
        g.damage(item.object, Target::Player(controller), amount);
    } else {
        damage_target(g, item, 0, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_with_at_least::<2>),
        put_two_quest_counters_then_when_you_do,
        "One for My Baby \u{2014} Whenever you attack with two or more creatures, put two quest counters on Craig Boone. When you do, Craig Boone deals damage equal to the number of quest counters on it to up to one target creature unless that creature's controller has Craig Boone deal that much damage to them.",
    )],
    delayed: &[delayed_trigger(
        damage_unless_controller_takes_it,
        "When you do, Craig Boone deals damage equal to the number of quest counters on it to up to one target creature unless that creature's controller has Craig Boone deal that much damage to them.",
    )
    .targets(&[targets::CREATURE.optional()])],
    ..oracle::CRAIG_BOONE_NOVAC_GUARD
};
