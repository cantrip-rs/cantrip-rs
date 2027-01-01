use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if a player's life total is less than or equal to half their starting life total."
/// (CR 601.2f, 103.4): any player still in the game, the caster included, each against their own starting life total.
fn two_less_if_a_player_is_at_half_life_or_less(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let state = q.state();
    let someone = state.apnap().any(|p| {
        let player = state.player(p);
        2 * player.life <= player.starting_life
    });
    if someone { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Destroy all creatures." (CR 701.8a)
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[two_less_if_a_player_is_at_half_life_or_less],
    spell: spell(&[], effects::destroy_all_creatures),
    ..oracle::GAME_OVER
};
