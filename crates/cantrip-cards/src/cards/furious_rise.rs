use cantrip_api::*;
use cantrip_mechanics::{ferocious, library, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, if you control a creature with power 4 or greater, exile the top card of your library.
/// You may play that card until you exile another card with this enchantment" (CR 603.4, 611.2a, 305.1): the intervening "if" is
/// asked as the step begins and again as the trigger resolves; the exile is not optional, and the next card this enchantment
/// exiles ends this one's permission (`library::exile_top_play_until_another_exiled_with`), not this enchantment leaving.
fn exile_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_until_another_exiled_with(g, item.controller, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        exile_the_top_card,
        "At the beginning of your end step, if you control a creature with power 4 or greater, exile the top card of your library. You may play that card until you exile another card with this enchantment.",
    )
    .condition(ferocious::you_control_asked)],
    ..oracle::FURIOUS_RISE
};
