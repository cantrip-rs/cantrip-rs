use cantrip_api::*;
use cantrip_mechanics::cards_in_hand;
use cantrip_oracle as oracle;

/// "A player has no cards in hand": any player still in the game (CR 800.4a), a token put into a hand being no card.
fn a_player_has_no_cards(q: &dyn Query) -> bool {
    q.state().apnap().any(|player| cards_in_hand(q, player) == 0)
}

/// "This creature can't attack or block unless a player has no cards in hand" (CR 508.1c, 509.1b): asked as attackers and
/// blockers are declared, and never again once it is in combat (the ruling).
fn attack_rule(q: &dyn Query, asker: &Asker, attacker: ObjectId, _defender: Target) -> bool {
    attacker != asker.source || a_player_has_no_cards(q)
}

fn block_rule(q: &dyn Query, source: ObjectId, blocker: ObjectId, _attacker: ObjectId) -> bool {
    blocker != source || a_player_has_no_cards(q)
}

pub static CARD: CardDef = CardDef { attack_rules: &[attack_rule], block_rules: &[block_rule], ..oracle::LUPINE_PROTOTYPE };
