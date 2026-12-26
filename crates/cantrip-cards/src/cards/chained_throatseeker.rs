use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature can't attack unless defending player is poisoned" (CR 508.1c): asked as attackers are declared; the defending
/// player is the one this creature attacks (CR 506.2), and it needs at least one poison counter.
fn attacks_only_if_defending_player_is_poisoned(q: &dyn Query, asker: &Asker, attacker: ObjectId, defender: Target) -> bool {
    attacker != asker.source || defending_player_of(q.state(), defender).is_some_and(|player| q.state().player(player).poison() > 0)
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[attacks_only_if_defending_player_is_poisoned],
    ..oracle::CHAINED_THROATSEEKER
};
