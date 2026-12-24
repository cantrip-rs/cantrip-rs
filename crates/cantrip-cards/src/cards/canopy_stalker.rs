use cantrip_api::*;
use cantrip_mechanics::{combat, effects, history, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "You gain 1 life for each creature that died this turn" (CR 119.3, 700.4), counted as the ability resolves. Every creature that
/// died counts, whoever controlled it, and this one counts too if it was a creature as it died.
fn gain_life_for_each_creature_died_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = history::creatures_died_this_turn(g, None) as i32;
    effects::gain_life(g, item, died)
}

pub static CARD: CardDef = CardDef {
    // "This creature must be blocked if able" (CR 509.1c): one blocker is enough.
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    abilities: &[triggered(
        THIS_DIES,
        gain_life_for_each_creature_died_this_turn,
        "When this creature dies, you gain 1 life for each creature that died this turn.",
    )],
    ..oracle::CANOPY_STALKER
};
