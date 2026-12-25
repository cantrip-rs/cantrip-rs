use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

/// "Exile the top card of your library. Until your next end step, you may play it." A permission to play, so a land may be the turn's
/// land drop (CR 305.1).
fn exile_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_until_your_next_end_step(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, exile_the_top_card, "{T}: Exile the top card of your library. Until your next end step, you may play it.")],
    ..oracle::YASMIN_KHAN
};
