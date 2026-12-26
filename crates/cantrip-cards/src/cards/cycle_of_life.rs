use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you cast this turn" (CR 115.1): a creature on the battlefield whose spell its controller cast this turn
/// (CR 601.2a), the spell's object or the permanent it became (CR 400.7). Asked as the ability is put on the stack and again as
/// it resolves (CR 608.2b); a creature cast on an earlier turn is no legal target.
fn creature_you_cast_this_turn(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.history().casts_by(asker.controller).any(|c| c.spell == id || q.obj(c.spell).became == Some(id)))
}

/// "Target creature you cast this turn has base power and toughness 0/1 until your next upkeep. At the beginning of your next
/// upkeep, put a +1/+1 counter on that creature." (CR 613.4b, 611.2a, 603.7): the creature in target slot 0, if still legal, gets
/// a layer 7b setting effect that lasts until the next upkeep of this ability's controller, and the card's delayed ability 0 is
/// set up about it for that same player's next upkeep (CR 603.7e: "your" is that player). A creature that has left the battlefield
/// by then is a new object (CR 400.7) and gets no counter.
fn target_creature_base_0_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(
        item.object,
        creature,
        EffectKind::SetPt(0, 1),
        Duration::UntilNextStepOf { step: Step::Upkeep, player: Some(item.controller) },
    );
    g.delayed_trigger_about(
        DelayedWhen::Step { step: Step::Upkeep, on_turn_of: Some(item.controller) },
        item.object,
        item.controller,
        AbilityRef::delayed(item.ability.card, 0),
        &[creature],
    );
    Ok(())
}

/// "At the beginning of your next upkeep, put a +1/+1 counter on that creature." (CR 122.1): the creature carried by the
/// delayed ability, if it is still the same object (CR 400.7).
fn put_plus_one_counter_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let carried: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|&card| is_live(g, card)).collect();
    effects::counters_on_each(g, &carried, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Return this enchantment to its owner's hand" is the cost (CR 601.2h): no mana, and it is paid as it is activated.
    abilities: &[ability(
        RETURN_THIS,
        target_creature_base_0_1,
        "Return this enchantment to its owner's hand: Target creature you cast this turn has base power and toughness 0/1 until your next upkeep. At the beginning of your next upkeep, put a +1/+1 counter on that creature.",
    )
    .targets(&[target(creature_you_cast_this_turn)])],
    delayed: &[delayed_trigger(
        put_plus_one_counter_on_that_creature,
        "At the beginning of your next upkeep, put a +1/+1 counter on that creature.",
    )],
    ..oracle::CYCLE_OF_LIFE
};
