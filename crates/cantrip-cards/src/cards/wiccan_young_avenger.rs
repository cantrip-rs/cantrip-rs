use cantrip_api::*;
use cantrip_mechanics::{library::exile_top_play_until_your_next_end_step, triggers::NONCREATURE_SPELL_YOU_CAST};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. Until your next end step, you may play that card" (CR 406, 305.1): the card leaves, and a land
/// among it may be the turn's land drop under the ordinary rules; the grant ends at the beginning of the controller's next end step.
fn exile_top_card_play_until_your_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_top_play_until_your_next_end_step(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        NONCREATURE_SPELL_YOU_CAST,
        exile_top_card_play_until_your_next_end_step,
        "Whenever you cast a noncreature spell, exile the top card of your library. Until your next end step, you may play that card.",
    )],
    ..oracle::WICCAN_YOUNG_AVENGER
};
