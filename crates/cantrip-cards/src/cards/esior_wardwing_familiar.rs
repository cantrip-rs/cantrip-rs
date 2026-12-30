use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Spells your opponents cast that target one or more commanders you control cost {3} more to cast" (CR 601.2f, 903.3d): a
/// commander you control is a permanent that is a commander; {3} once however many are targeted (the ruling). Spells only,
/// not abilities.
fn spells_targeting_your_commanders_cost_3_more(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Spell(_) = costed else { return CostDelta::NONE };
    let you = q.controller(source);
    let yours = |id: ObjectId| q.is_on_battlefield(id) && q.controller(id) == you && q.state().obj(id).commander;
    if q.state().opponents(you).any(|opponent| opponent == player) && targets.iter().filter_map(|t| t.object()).any(yours) {
        CostDelta::more(3)
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[spells_targeting_your_commanders_cost_3_more], ..oracle::ESIOR_WARDWING_FAMILIAR };
