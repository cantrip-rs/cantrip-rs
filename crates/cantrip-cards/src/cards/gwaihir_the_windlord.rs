use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, other_of_subtype_you_control};
use cantrip_mechanics::{history, lands};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast as long as you've drawn two or more cards this turn." (CR 601.2f, 118.7a): generic mana
/// only, judged as the total cost is determined.
fn two_less_if_you_drew_two_or_more(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if history::drawn_this_turn(q, player) >= 2 { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[two_less_if_you_drew_two_or_more],
    statics: &[static_ability(Layer::Ability, other_of_subtype_you_control::<{ lands::sub(Subtype::Bird) }>, have_vigilance, "Other Birds you control have vigilance.")],
    ..oracle::GWAIHIR_THE_WINDLORD
};
