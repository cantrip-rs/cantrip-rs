use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if there is a land card in your graveyard" (CR 601.2f, 118.7a): its own cost, counted as the
/// cost is determined, from the cards as they are in the graveyard. A land card in the graveyard takes the {2} off once.
fn costs_2_less_if_a_land_card_in_your_graveyard(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if q.graveyard_of(player).iter().any(|&card| q.chars(card).is(CardType::Land)) { CostDelta::less(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[costs_2_less_if_a_land_card_in_your_graveyard],
    abilities: &[triggered(THIS_ENTERS, effects::may_damage_first_target::<2>, "When this creature enters, you may have it deal 2 damage to target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::IGNEOUS_ELEMENTAL
};
