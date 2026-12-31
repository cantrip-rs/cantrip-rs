use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each land your opponents control that could produce {C}." (CR 106.7, 601.2f): counted
/// as the cost is determined; only generic mana is reduced.
fn for_each_colorless_producing_land(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let lands = q.state().battlefield().iter().filter(|&&id| {
        let other = q.controller(id);
        q.state().opponents(player).any(|o| o == other) && q.chars(id).is(CardType::Land) && q.producible_types(id).1
    });
    CostDelta::less(lands.count() as u32)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[for_each_colorless_producing_land],
    abilities: &[triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this creature enters, destroy target nonbasic land an opponent controls.")
        .targets(&[targets::NONBASIC_LAND_AN_OPPONENT_CONTROLS])],
    ..oracle::OBSIDIAN_CHARMAW
};
