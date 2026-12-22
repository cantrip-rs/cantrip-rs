use cantrip_api::*;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// "If an opponent had an artifact enter the battlefield under their control this turn" (CR 118.9): an opponent's artifact
/// entered under that opponent's control this turn; the caster's own artifacts do not count.
fn an_opponent_had_an_artifact_enter_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents_ever(asker.controller).any(|opponent| history::artifact_entered_under_control_this_turn(q.history(), opponent))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_4_4_beast),
    ways: &[way(cost("{1}{G}"), ZoneKind::Hand, "Pay {1}{G}").condition(an_opponent_had_an_artifact_enter_this_turn)],
    ..oracle::BALOTH_CAGE_TRAP
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_4_4];
