use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each end step, draw a card for each opponent who drew two or more cards this turn, then create a Treasure
/// token for each opponent who had two or more lands enter the battlefield under their control this turn." (CR 603.2, 121.1,
/// 111.10a). Each opponent is counted on its own: the history of this turn holds every draw and every entry, so an opponent with
/// one draw and one land counts for neither, and each qualifying opponent gives one card or one Treasure, the controller's.
fn draw_then_treasure_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let drawers = opponents.iter().filter(|&&p| g.history().drawn(p) >= 2).count();
    let treasures = opponents
        .iter()
        .filter(|&&p| g.history().entered().filter(|e| e.controller == p && e.is(CardType::Land)).count() >= 2)
        .count();
    effects::draw(g, item, drawers as u32)?;
    g.end_sentence();
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, treasures as u32, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        draw_then_treasure_for_each_opponent,
        "At the beginning of each end step, draw a card for each opponent who drew two or more cards this turn, then create a Treasure token for each opponent who had two or more lands enter the battlefield under their control this turn.",
    )],
    ..oracle::SMUGGLERS_SHARE
};
