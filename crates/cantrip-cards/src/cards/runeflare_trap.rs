use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "If an opponent drew three or more cards this turn" (CR 121.1): an opponent's draws this turn, the caster's own do not count.
fn an_opponent_drew_three_cards_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|opponent| history::drawn_this_turn(q, opponent) >= 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::damage_target_player_for_cards_in_hand),
    ways: &[way(cost("{R}"), ZoneKind::Hand, "Pay {R}").condition(an_opponent_drew_three_cards_this_turn)],
    ..oracle::RUNEFLARE_TRAP
};
