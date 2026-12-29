use cantrip_api::*;
use cantrip_mechanics::triggers::YOU_PLAY_A_LAND_OR_CAST_A_SPELL;
use cantrip_mechanics::{cards_in_hand, discard_chosen, effects};
use cantrip_oracle as oracle;

/// "Draw a card if you have no cards in hand. Otherwise, discard a card." (CR 121.1, 701.9a, 608.2h): the hand is counted as
/// the ability resolves.
fn draw_or_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if cards_in_hand(g, item.controller) == 0 {
        effects::draw_a_card(g, item)?;
    } else {
        discard_chosen(g, item.controller, item.object, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_PLAY_A_LAND_OR_CAST_A_SPELL,
        draw_or_discard,
        "Whenever you play a land or cast a spell, draw a card if you have no cards in hand. Otherwise, discard a card.",
    )],
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    ..oracle::FLUBS_THE_FOOL
};
