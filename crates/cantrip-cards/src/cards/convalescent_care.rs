use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you have 5 or less life" (CR 603.4): checked as the ability triggers and again as it resolves.
fn you_have_five_or_less_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life <= 5
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::gain_life_then_draw::<3, 1>,
        "At the beginning of your upkeep, if you have 5 or less life, you gain 3 life and draw a card.",
    )
    .condition(you_have_five_or_less_life)],
    ..oracle::CONVALESCENT_CARE
};
