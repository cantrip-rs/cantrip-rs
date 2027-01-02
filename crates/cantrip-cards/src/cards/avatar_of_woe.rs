use cantrip_api::*;
use cantrip_mechanics::{effects, graveyards, targets};
use cantrip_oracle as oracle;

/// "If there are ten or more creature cards total in all graveyards, this spell costs {6} less to cast." Every player's graveyard
/// counts, and the count is taken as the total cost is determined (CR 601.2f); only the generic {6} is reduced.
fn less_with_ten_creature_cards_in_all_graveyards(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if graveyards::creature_cards_in_graveyards(q).count() >= 10 { CostDelta::less(6) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_with_ten_creature_cards_in_all_graveyards],
    abilities: &[ability(TAP, effects::destroy_first_target_no_regen, "{T}: Destroy target creature. It can't be regenerated.").targets(&[targets::CREATURE])],
    ..oracle::AVATAR_OF_WOE
};
