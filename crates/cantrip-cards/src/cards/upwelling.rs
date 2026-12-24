use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Players don't lose unspent mana as steps and phases end" (CR 500.5): every player's unspent mana, of every type, stays in
/// its pool while Upwelling is on the battlefield. Upwelling has no controller-only condition, so the rule reads every player.
fn keeps_all_mana(_: &dyn Query, _: &Asker, _: PlayerId, _: Mana) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    mana_kept: &[keeps_all_mana],
    ..oracle::UPWELLING
};
