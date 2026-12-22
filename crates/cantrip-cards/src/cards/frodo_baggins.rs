use cantrip_api::*;
use cantrip_mechanics::{combat, the_ring, triggers};
use cantrip_oracle as oracle;

/// "As long as Frodo Baggins is your Ring-bearer, it must be blocked if able" (CR 509.1c, 701.54e): the requirement is on Frodo as an
/// attacker, and it lasts only while Frodo is the Ring-bearer - asked as each block is declared, so another creature chosen as the
/// Ring-bearer, or Frodo's control changing, ends it.
fn must_be_blocked_while_ring_bearer(q: &dyn Query, source: ObjectId, attacker: ObjectId) -> bool {
    q.is_ring_bearer(source) && combat::this_must_be_blocked_if_able(q, source, attacker)
}

/// "Whenever Frodo Baggins or another legendary creature you control enters, the Ring tempts you" (CR 603.6a, 701.54a): the trigger is
/// `LEGENDARY_CREATURE_YOU_CONTROL_ENTERS`, which includes Frodo itself and asks no more of the creature than that it is legendary.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LEGENDARY_CREATURE_YOU_CONTROL_ENTERS,
        the_ring::the_ring_tempts_you,
        "Whenever Frodo Baggins or another legendary creature you control enters, the Ring tempts you.",
    )],
    must_be_blocked: &[must_be_blocked_while_ring_bearer],
    ..oracle::FRODO_BAGGINS
};
