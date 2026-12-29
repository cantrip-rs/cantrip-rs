use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Choose a color. Target player reveals their hand and discards all cards of that color" (CR 105.1, 701.9b, 608.2c): the
/// controller chooses the color as the spell resolves, if the target is still a legal target (CR 608.2b). The whole hand is
/// revealed; the cards of that color are discarded together, and nothing is discarded if none is of it.
fn target_player_reveals_hand_and_discards_the_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let color = cantrip_mechanics::choose_color(g, item.controller, item.object)?;
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    let matching: Vec<ObjectId> = hand.into_iter().filter(|&card| g.chars(card).colors.has(color)).collect();
    g.discard_revealed(&matching);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_reveals_hand_and_discards_the_chosen_color),
    ..oracle::PERSECUTE
};
