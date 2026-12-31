use cantrip_api::*;
use cantrip_mechanics::{effects, exile_and_return_target_0, targets, triggers};
use cantrip_oracle as oracle;

const MAY_FLICKER: Question = Question::new("MayExileAndReturn", "exile the target creature, then return it?", "", "Exile and return it", "Leave it");

/// "Whenever a creature is exiled from the battlefield" (CR 603.6c, 603.10a): anyone's creature, this one too, as it last was on
/// the battlefield, a token included.
fn a_creature_is_exiled(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Exile) && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "You may exile another target creature you control, then return that card to the battlefield under its owner's control."
/// (CR 603.5, 608.2d): asked as the ability resolves, if the target is still legal; a token doesn't come back (CR 111.7).
fn may_exile_and_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::object(g, item, 0).is_none() || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_FLICKER))? {
        return Ok(());
    }
    exile_and_return_target_0(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, a_creature_is_exiled),
            effects::plus_one_counter_on_this,
            "Whenever a creature is exiled from the battlefield, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            may_exile_and_return,
            "At the beginning of your end step, you may exile another target creature you control, then return that card to the battlefield under its owner's control.",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    ..oracle::SOULHERDER
};
