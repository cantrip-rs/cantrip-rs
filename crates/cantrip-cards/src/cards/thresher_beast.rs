use cantrip_api::*;
use cantrip_mechanics::{rampage, sacrifice_chosen};
use cantrip_oracle as oracle;

/// The player this creature attacked, the one defending it (CR 508.5, 509.1h), sacrifices a land of their choice.
fn defending_player_sacrifices_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(defending) = g.defending_player(item.object) else { return Ok(()) };
    sacrifice_chosen(g, defending, item.object, 1, |c| c.is(CardType::Land)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::BECAME_BLOCKED, rampage::this_becomes_blocked),
        defending_player_sacrifices_a_land,
        "Whenever this creature becomes blocked, defending player sacrifices a land of their choice.",
    )],
    ..oracle::THRESHER_BEAST
};
