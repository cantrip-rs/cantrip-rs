use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This creature can't attack unless defending player is the monarch" (CR 508.1c): asked as attackers are declared, of the
/// player this creature attacks (or the controller of the planeswalker or battle it attacks). Once declared it stays in combat
/// if that player stops being the monarch (CR 506.4).
fn attacks_only_a_defending_monarch(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    if attacker != asker.source {
        return true;
    }
    defending_player_of(q.state(), at).is_some_and(|defender| q.state().player(defender).monarch)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::become_monarch, "When this creature enters, you become the monarch.")],
    attack_rules: &[attacks_only_a_defending_monarch],
    ..oracle::CROWN_HUNTER_HIRELING
};
