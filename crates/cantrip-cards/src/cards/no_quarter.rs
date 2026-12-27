use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a creature becomes blocked by a creature with lesser power" (CR 509.3d, 603.2): the blocking creature, about which the
/// trigger is, when it has less power than the creature it blocks.
fn blocked_by_lesser_power(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event.becomes_blocked_by() {
        Some((blocker, attacker)) if q.chars(blocker).power < q.chars(attacker).power => Fired::about(Target::Object(blocker)),
        _ => None,
    }
}

/// "Whenever a creature blocks a creature with lesser power" (CR 509.3b, 603.2): the attacking creature, about which the trigger is,
/// when the blocker has more power than it.
fn blocks_lesser_power(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, attacker, .. } if q.chars(*attacker).power < q.chars(*blocker).power => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BLOCKS, blocked_by_lesser_power),
            effects::destroy_subject,
            "Whenever a creature becomes blocked by a creature with lesser power, destroy the blocking creature.",
        ),
        triggered(
            when_asked(EventMask::BLOCKS, blocks_lesser_power),
            effects::destroy_subject,
            "Whenever a creature blocks a creature with lesser power, destroy the attacking creature.",
        ),
    ],
    ..oracle::NO_QUARTER
};
