use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each counter among players and permanents" (CR 601.2f, 122.1): counted as the spell is
/// cast. The counters are those of every kind on every player and on every permanent. Generic mana only (CR 118.7a).
fn less_for_each_counter_among_players_and_permanents(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let state = q.state();
    let players: u32 = state.apnap().map(|p| PlayerCounter::ALL.into_iter().map(|kind| kind.on(state.player(p))).sum::<u32>()).sum();
    let permanents: u32 = state.battlefield().iter().map(|&id| state.obj(id).counters_in_all() as u32).sum();
    CostDelta::less(players + permanents)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_counter_among_players_and_permanents],
    enters: Some(mana::enters_tapped),
    ..oracle::LUMBERING_MEGASLOTH
};
