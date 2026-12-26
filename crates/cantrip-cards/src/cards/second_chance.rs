use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "If you have 5 or less life" (CR 603.4): asked as the ability triggers and again as it resolves.
fn five_or_less_life(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).life <= 5
}

/// "Sacrifice this enchantment and take an extra turn after this one" (CR 701.21a, 500.7): the turn is taken even if there is no enchantment left
/// to sacrifice (the 2010-06-15 ruling).
fn sacrifice_this_and_take_an_extra_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::sacrifice_self(g, item)?;
    effects::take_an_extra_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_this_and_take_an_extra_turn,
        "At the beginning of your upkeep, if you have 5 or less life, sacrifice this enchantment and take an extra turn after this one.",
    )
    .condition(five_or_less_life)],
    ..oracle::SECOND_CHANCE
};
