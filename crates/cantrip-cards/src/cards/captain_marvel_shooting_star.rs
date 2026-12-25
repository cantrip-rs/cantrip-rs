use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature other than Captain Marvel is exiled from the battlefield" (CR 603.6c, 603.10a): anyone's, as it last was
/// on the battlefield, token or not. The ability is about it, for "its power".
fn another_creature_is_exiled(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Exile) && *old != source && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*old))
        }
        _ => None,
    }
}

/// "You gain life equal to its power" (CR 119.3, 608.2h): the power it last had on the battlefield. One below zero gains none
/// (CR 107.1b).
fn gain_life_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let power = targets::power_or_last_known(g, creature);
    effects::gain_life(g, item, power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            effects::exile_first_target_its_controller_gains_its_power,
            "Whenever Captain Marvel enters or attacks, exile up to one target creature. That creature's controller gains life equal to its power.",
        )
        .targets(&[up_to_one(targets::creature_filter)]),
        triggered(
            when(EventMask::ZONE_CHANGE, another_creature_is_exiled),
            gain_life_equal_to_its_power,
            "Whenever a creature other than Captain Marvel is exiled from the battlefield, you gain life equal to its power.",
        ),
    ],
    ..oracle::CAPTAIN_MARVEL_SHOOTING_STAR
};
