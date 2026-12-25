use cantrip_api::*;
use cantrip_mechanics::{effects, history::drawn_this_turn};
use cantrip_oracle as oracle;

/// "This ability costs {4}{B} less to activate if you've drawn three or more cards this turn" (CR 601.2f, 602.2b): asked as the
/// ability is activated, the controller's draws this turn counted then. The whole cost is taken off, its {B} as black mana.
fn costs_all_if_you_drew_three(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    if drawn_this_turn(q, asker.controller) >= 3 {
        CostDelta::less_mana(mana("{4}{B}"))
    } else {
        CostDelta::NONE
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{B}"),
        effects::each_opponent_loses_life_you_gain_life::<2>,
        "{4}{B}: Each opponent loses 2 life and you gain 2 life. This ability costs {4}{B} less to activate if you've drawn three or more cards this turn. Activate only once each turn.",
    )
    .once_each_turn()
    .cost_change(costs_all_if_you_drew_three)],
    ..oracle::KAMI_OF_JEALOUS_THIRST
};
