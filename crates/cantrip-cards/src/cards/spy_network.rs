use cantrip_api::*;
use cantrip_mechanics::{hand, library, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Look at target player's hand, the top card of that player's library, and any face-down creatures they control. Look at the top four
/// cards of your library, then put them back in any order" (CR 701.20e, 708.5, 401.4): the spell's controller alone sees them. With the
/// target illegal nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    hand::look_at_target_players_hand(g, item)?;
    let mut hidden = top_of_library(g, player, 1);
    hidden.extend(g.permanents_of(player).into_iter().filter(|&id| g.obj(id).face_down && g.chars(id).is(CardType::Creature)));
    g.look_at(item.controller, &hidden);
    library::look_at_top_put_back_in_any_order(g, item.controller, item.controller, item.object, 4)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], effect), ..oracle::SPY_NETWORK };
