use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another enchantment you control enters and whenever you fully unlock a Room" (CR 603.2, 700.7,
/// 709.5i): this permanent entering counts whether or not it is an enchantment then.
fn this_or_another_enchantment_enters_or_a_room_is_fully_unlocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>(q, me, event)
        .or_else(|| triggers::you_fully_unlock_a_room(q, me, event))
}

const EERIE_THIS_OR_ANOTHER: Trigger =
    when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::DOOR_UNLOCKED.0), this_or_another_enchantment_enters_or_a_room_is_fully_unlocked);

/// "Stun counters can't be removed from permanents your opponents control" (CR 101.2, 122.1d): one that would untap neither
/// untaps nor loses a counter (the ruling).
fn stun_counters_stay_on_your_opponents_permanents(q: &dyn Query, asker: &Asker, _: ObjectId, controller: PlayerId, kind: CounterKind) -> bool {
    kind == CounterKind::Stun && q.state().opponents(asker.controller).any(|opponent| opponent == controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EERIE_THIS_OR_ANOTHER,
        effects::tap_and_stun::<1>,
        "Eerie \u{2014} Whenever this creature or another enchantment you control enters and whenever you fully unlock a Room, tap up to one target creature and put a stun counter on it.",
    )
    .targets(&[targets::CREATURE.optional()])],
    counter_removal_bans: &[stun_counters_stay_on_your_opponents_permanents],
    ..oracle::FEAR_OF_SLEEP_PARALYSIS
};
