use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, monstrosity};
use cantrip_oracle as oracle;

const MONSTROSITY: &str = "{7}{G}{G}: Monstrosity 5. This ability costs {1} less to activate for each creature card in your graveyard. (If this creature isn't monstrous, put five +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_creature_card_in_your_graveyard],
    abilities: &[ability(cost("{7}{G}{G}"), monstrosity::monstrosity_of_this::<5>, MONSTROSITY).cost_change(cost_reduction::ability_cheaper_per_creature_card_in_your_graveyard)],
    ..oracle::NEMESIS_OF_MORTALS
};
