use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This spell costs {3} less to cast if it targets a creature whose controller has eight or more cards in their graveyard."
/// (CR 601.2f, 118.7a, 404.1): judged once the target is announced, as the total cost is determined; generic mana only, which
/// the {X} in the cost is. The spell's one target is always a creature, so its type is not asked again. The graveyard is its
/// controller's, whoever cast the spell.
fn less_if_it_targets_a_creature_whose_controller_has_eight_in_graveyard(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, targets: &[Target]) -> CostDelta {
    let big = targets.iter().filter_map(|t| t.object()).any(|creature| q.state().graveyard_cards(q.controller(creature)).count() >= 8);
    if big { CostDelta::less(3) } else { CostDelta::NONE }
}

/// "Gain control of target creature with mana value X." (CR 613.1b, 611.2a, 107.3a): the shared gain-control effect, for good.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_MANA_VALUE_X], effects::gain_control_of_target),
    own_cost_changes: &[less_if_it_targets_a_creature_whose_controller_has_eight_in_graveyard],
    late_targets: true,
    ..oracle::LULLMAGES_DOMINATION
};
