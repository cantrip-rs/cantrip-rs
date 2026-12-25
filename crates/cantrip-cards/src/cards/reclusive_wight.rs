use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you control another nonland permanent" (CR 603.4, 109.5): the intervening "if", asked as the upkeep trigger happens and again as
/// it resolves.
fn you_control_another_nonland_permanent(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| id != asker.source && !q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::sacrifice_self,
        "At the beginning of your upkeep, if you control another nonland permanent, sacrifice this creature.",
    )
    .condition(you_control_another_nonland_permanent)],
    ..oracle::RECLUSIVE_WIGHT
};
