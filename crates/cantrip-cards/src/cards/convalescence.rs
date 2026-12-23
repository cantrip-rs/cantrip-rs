use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "If you have 10 or less life" (CR 603.4): the intervening "if" of the upkeep trigger, read as it triggers and as it resolves.
fn ten_or_less_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life <= 10
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, effects::gain_one_life, "At the beginning of your upkeep, if you have 10 or less life, you gain 1 life.")
        .condition(ten_or_less_life)],
    ..oracle::CONVALESCENCE
};
