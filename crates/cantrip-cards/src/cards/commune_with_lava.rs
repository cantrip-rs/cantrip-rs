use cantrip_api::*;
use cantrip_mechanics::library::exile_top_play_until_end_of_next_turn;
use cantrip_oracle as oracle;

/// "Exile the top X cards of your library. Until the end of your next turn, you may play those cards" (CR 107.3, 608.2d):
/// X is the spell's announced value, and an X of zero exiles nothing.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_top_play_until_end_of_next_turn(g, item.controller, item.x as usize);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::COMMUNE_WITH_LAVA };
