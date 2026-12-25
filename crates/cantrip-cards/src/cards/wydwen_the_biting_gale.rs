use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{U}{B}, Pay 1 life: Return Wydwen to its owner's hand." (CR 118.3, 602.2): the mana and the life are the cost.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}{B}").and(life(1)), effects::return_this_to_hand, "{U}{B}, Pay 1 life: Return Wydwen to its owner's hand.")],
    ..oracle::WYDWEN_THE_BITING_GALE
};
