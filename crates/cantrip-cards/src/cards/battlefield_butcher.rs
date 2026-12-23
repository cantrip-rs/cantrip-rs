use cantrip_api::*;
use cantrip_mechanics::{creature_cards_in_graveyard, effects};
use cantrip_oracle as oracle;

/// "This ability costs {1} less to activate for each creature card in your graveyard" (CR 601.2f, 602.2b): counted as the ability
/// is activated, the cards as they are in the activator's graveyard, tokens not counted. Generic mana only, so {T} is untouched
/// and the cost never comes to less than {0} (CR 118.7).
fn costs_1_less_per_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(creature_cards_in_graveyard(q, asker.controller) as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{5}").and(TAP), effects::each_opponent_loses_2_life, "{5}, {T}: Each opponent loses 2 life. This ability costs {1} less to activate for each creature card in your graveyard.")
        .cost_change(costs_1_less_per_creature_card_in_your_graveyard)],
    ..oracle::BATTLEFIELD_BUTCHER
};
