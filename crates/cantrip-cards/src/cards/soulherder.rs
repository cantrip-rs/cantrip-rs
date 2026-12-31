use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature is exiled from the battlefield" (CR 603.10a, 701.13a): a creature, anyone's and a token too, moving from the
/// battlefield to exile, looked back on as it last existed there. Soulherder exiled itself triggers it as well, and gets no counter
/// (CR 400.7).
fn creature_exiled_from_battlefield(q: &dyn Query, _source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Exile) && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "You may exile another target creature you control, then return that card to the battlefield under its owner's control." (CR
/// 608.2c, 400.7, 110.2a): the "may" is asked as the ability resolves, only if the target is still legal; the card comes back under
/// its owner's control, as a new object, and a token does not come back (CR 111.7).
fn exile_and_return_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::may_exile_then_return(g, item, creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, creature_exiled_from_battlefield),
            effects::plus_one_counter_on_this,
            "Whenever a creature is exiled from the battlefield, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            exile_and_return_it,
            "At the beginning of your end step, you may exile another target creature you control, then return that card to the battlefield under its owner's control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::SOULHERDER
};
