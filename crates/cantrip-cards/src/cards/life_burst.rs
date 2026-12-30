use cantrip_api::*;
use cantrip_mechanics::{graveyards, library::object_names, targets};
use cantrip_oracle as oracle;

const NAME: &str = "Life Burst";

/// "Target player gains 4 life, then gains 4 life for each card named Life Burst in each graveyard." The first gain is made,
/// then the cards are counted once, as the spell resolves (CR 608.2c, 608.2h); the spell itself is still on the stack, so it is
/// not among them (CR 608.2n). A card counts if one of its names, as it has them in the graveyard, is Life Burst (CR 201.2a).
/// Nothing happens if the target is no longer legal as the spell resolves (CR 608.2b).
fn target_player_gains_four_then_four_for_each_named_life_burst(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.gain_life(player, 4);
    g.end_sentence();
    let named = graveyards::cards_in_graveyards(g.state())
        .filter(|&card| object_names(g, card).contains(&NAME))
        .count() as i32;
    g.gain_life(player, 4 * named);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_gains_four_then_four_for_each_named_life_burst),
    ..oracle::LIFE_BURST
};
