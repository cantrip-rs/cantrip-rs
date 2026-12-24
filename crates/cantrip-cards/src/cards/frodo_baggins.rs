use cantrip_api::*;
use cantrip_mechanics::{combat, the_ring, triggers};
use cantrip_oracle as oracle;

/// "As long as Frodo Baggins is your Ring-bearer, it must be blocked if able" (CR 509.1c, 701.54e): the requirement is on Frodo as an
/// attacker, and it lasts only while Frodo is the Ring-bearer - asked as each block is declared, so another creature chosen as the
/// Ring-bearer, or Frodo's control changing, ends it.
fn must_be_blocked_while_ring_bearer(q: &dyn Query, source: ObjectId, attacker: ObjectId) -> bool {
    q.is_ring_bearer(source) && combat::this_must_be_blocked_if_able(q, source, attacker)
}

/// "Whenever Frodo Baggins or another legendary creature you control enters, the Ring tempts you" (CR 603.6a, 701.54a): this
/// permanent entering asks nothing more of it, so a copy that is not legendary (Spark Double, Helm of the Host) triggers too; another
/// creature has to be legendary and under your control. One trigger for one creature that enters.
fn this_or_another_legendary_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| triggers::legendary_creature_you_control_enters(q, me, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_legendary_creature_you_control_enters),
        the_ring::the_ring_tempts_you,
        "Whenever Frodo Baggins or another legendary creature you control enters, the Ring tempts you.",
    )],
    must_be_blocked: &[must_be_blocked_while_ring_bearer],
    ..oracle::FRODO_BAGGINS
};
