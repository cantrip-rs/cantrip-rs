use cantrip_api::*;
use cantrip_mechanics::{commander, effects, targets};
use cantrip_oracle as oracle;

fn target_player_draws_x_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_draws(g, item, 0, u32::from(item.x));
    Ok(())
}

fn target_player_mills_twice_x_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.mill(player, 2 * u32::from(item.x));
    }
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 700.2, 700.2d, 903.3d): each
/// mode has its own target, and both happen in printed order.
static MODAL: ModalDef = modes(&[
    mode(target_player_draws_x_cards, "Target player draws X cards.").targets(&[targets::PLAYER]),
    mode(target_player_mills_twice_x_cards, "Target player mills twice X cards.").targets(&[targets::PLAYER]),
])
.up_to_if(commander::you_control_a_commander, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::DROWN_IN_DREAMS };
