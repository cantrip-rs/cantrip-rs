use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "If an opponent gained life this turn, you may pay {B} rather than pay this spell's mana cost" (CR 118.9): one
/// opponent of the caster has gained life this turn; the caster's own life gain does not count.
fn an_opponent_gained_life_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|opponent| history::gained_life_this_turn(q, opponent))
}

/// "Target player loses 5 life and you gain 5 life" (CR 119.3, 608.2c): the target's life loss and your gain, as the spell resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], |g, item| effects::target_player_loses_life_you_gain_life(g, item, 5)),
    ways: &[way(cost("{B}"), ZoneKind::Hand, "Pay {B}").condition(an_opponent_gained_life_this_turn)],
    ..oracle::NEEDLEBITE_TRAP
};
