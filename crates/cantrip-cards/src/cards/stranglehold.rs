use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Your opponents can't search libraries." (CR 101.2, 701.23): an opponent may search no library, their own or another's, whoever
/// controls the spell or ability that tells them to. The rest of what it says is still done, a shuffle included.
fn your_opponents_cant_search(q: &dyn Query, asker: &Asker, _: PlayerId, player: PlayerId, kind: CauseKind) -> bool {
    !(matches!(kind, CauseKind::Search { .. }) && q.state().opponents(asker.controller).any(|o| o == player))
}

pub static CARD: CardDef = CardDef {
    cause_rules: &[your_opponents_cant_search],
    turn_begin: &[statics::OPPONENTS_SKIP_EXTRA_TURNS],
    ..oracle::STRANGLEHOLD
};
