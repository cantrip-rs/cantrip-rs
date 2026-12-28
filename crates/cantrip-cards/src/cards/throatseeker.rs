use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_mechanics::statics::{attacking_of_subtype_you_control, have_lifelink};
use cantrip_oracle as oracle;

/// "Unblocked attacking Ninjas you control" (CR 509.1h, 613.1f): an attacking Ninja creature of the source's controller, this
/// one included, that is not blocked. Before blockers are declared it is neither blocked nor unblocked (the ruling,
/// 2019-06-14), and one that was blocked stays blocked when its blockers leave.
fn unblocked_attacking_ninjas(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let state = view.state();
    attacking_of_subtype_you_control::<{ lands::sub(Subtype::Ninja) }>(view, source, affected, so_far)
        && state.turn.step() >= Step::DeclareBlockers
        && state.attackers.iter().any(|a| a.id == affected && !a.blocked)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, unblocked_attacking_ninjas, have_lifelink, "Unblocked attacking Ninjas you control have lifelink.")],
    ..oracle::THROATSEEKER
};
