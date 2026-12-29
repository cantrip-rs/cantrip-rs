use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Spells your opponents cast cost {2} more to cast" (CR 601.2f): the mana value is unchanged.
fn opponents_spells_cost_2_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(_) if q.state().opponents(q.controller(source)).any(|opponent| opponent == player) => CostDelta::more(2),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[opponents_spells_cost_2_more],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::each_opponent_loses_1_life,
        "At the beginning of your end step, each opponent loses 1 life.",
    )],
    ..oracle::GOD_PHARAOHS_STATUE
};
