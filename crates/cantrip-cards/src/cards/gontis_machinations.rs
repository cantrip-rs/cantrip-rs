use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each opponent loses 3 life. You gain life equal to the life lost this way." (CR 119.3): what they lost together.
fn drain_each_opponent_for_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_LOSE_LIFE_FOR_THE_FIRST_TIME_EACH_TURN,
            effects::you_get_energy::<1>,
            "Whenever you lose life for the first time each turn, you get {E}. (You get an energy counter. Damage causes loss of life.)",
        ),
        ability(
            Cost::pay_energy(2).and(SACRIFICE_THIS),
            drain_each_opponent_for_three,
            "Pay {E}{E}, Sacrifice this enchantment: Each opponent loses 3 life. You gain life equal to the life lost this way.",
        ),
    ],
    ..oracle::GONTIS_MACHINATIONS
};
