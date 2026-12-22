use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "As long as you're the monarch, creatures with power 2 or less can't attack you" (CR 508.1c, 726.1), as the attack is declared:
/// only attacks on the player are stopped, not on their planeswalkers.
fn small_creatures_cant_attack_you_the_monarch(q: &dyn Query, asker: &Asker, creature: ObjectId, at: Target) -> bool {
    let stopped = at == Target::Player(asker.controller)
        && q.state().player(asker.controller).monarch
        && q.chars(creature).power.is_some_and(|power| power <= 2);
    !stopped
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When Queen Mother Ramonda enters, you become the monarch.")],
    attack_rules: &[small_creatures_cant_attack_you_the_monarch],
    ..oracle::QUEEN_MOTHER_RAMONDA
};
