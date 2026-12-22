use cantrip_api::*;
use cantrip_mechanics::effects::that_creature_deals_damage_equal_to_its_power_to_first_target;
use cantrip_mechanics::{targets, undying};
use cantrip_oracle as oracle;

/// "Whenever this creature or another creature enters from your graveyard" (CR 603.6a): one ability with two conditions, so this
/// creature's own entry counts once. The graveyard is this creature's controller's; the creature may enter under anyone's control
/// (ruling 2011-01-22). The creature that entered is the subject.
fn creature_enters_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, from, to, .. }
            if to.is(ZoneKind::Battlefield)
                && from.is(ZoneKind::Graveyard)
                && from.player == me.controller
                && (*new == me.source || q.chars(*new).is(CardType::Creature)) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_enters_from_your_graveyard),
            that_creature_deals_damage_equal_to_its_power_to_first_target,
            "Whenever this creature or another creature enters from your graveyard, that creature deals damage equal to its power to any target.",
        )
        .targets(&[targets::ANY]),
        undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)"),
    ],
    ..oracle::FLAYER_OF_THE_HATEBOUND
};
