use cantrip_api::*;
use cantrip_mechanics::{effects, opening_hand};
use cantrip_oracle as oracle;

/// The life lost is what was really lost, over all opponents (CR 119.3, 608.2c).
fn drain_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::at_the_first_upkeep),
    delayed: &[delayed_trigger(
        drain_three,
        "at the beginning of the first upkeep, each opponent loses 3 life, then you gain life equal to the life lost this way.",
    )],
    ..oracle::CHANCELLOR_OF_THE_DROSS
};
