use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "An opponent has eight or more cards in their graveyard" (CR 404.1): any one opponent still in the game; a token is no card.
fn an_opponent_has_eight(q: &dyn Query, you: PlayerId) -> bool {
    q.state().opponents(you).any(|p| q.state().graveyard_cards(p).count() >= 8)
}

/// "This creature can't attack ... unless" (CR 508.1c): asked as attackers are declared, so one already attacking stays (ruling).
fn attacks_only_with_eight(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || an_opponent_has_eight(q, asker.controller)
}

/// "... or block unless" (CR 509.1b): asked as blockers are declared.
fn blocks_only_with_eight(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    blocker != source || an_opponent_has_eight(q, q.controller(source))
}

pub static CARD: CardDef = CardDef {
    attack_rules: &[attacks_only_with_eight],
    block_rules: &[blocks_only_with_eight],
    abilities: &[ability(cost("{2}").and(TAP), effects::target_player_mills::<2>, "{2}, {T}: Target player mills two cards.")
        .targets(&[targets::PLAYER])],
    ..oracle::RELIC_GOLEM
};
