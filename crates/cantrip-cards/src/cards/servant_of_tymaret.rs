use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, each opponent loses 1 life. You gain life equal to the life lost this way" (CR
/// 207.2c, 603.2, 119.3, 608.2c): every opponent loses the life together, and the controller gains only what was actually lost.
fn each_opponent_loses_1_you_gain_life_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_BECOMES_UNTAPPED,
            each_opponent_loses_1_you_gain_life_lost,
            "Inspired \u{2014} Whenever this creature becomes untapped, each opponent loses 1 life. You gain life equal to the life lost this way.",
        ),
        ability(cost("{2}{B}"), regenerate::this_effect, "{2}{B}: Regenerate this creature."),
    ],
    ..oracle::SERVANT_OF_TYMARET
};
