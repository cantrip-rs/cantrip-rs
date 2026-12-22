use cantrip_api::*;
use cantrip_mechanics::{effects, parley, tokens};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each nonland card revealed this way, you create a 3/3 green Elephant
/// creature token. Then each player draws a card."
fn parley_elephants(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = parley::reveal_counting_nonland(g);
    tokens::create(g, item.controller, &tokens::ELEPHANT_3_3, nonland)?;
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], parley_elephants), ..oracle::SELVALAS_CHARGE };

pub static EXTRA: &[&CardDef] = &[&tokens::ELEPHANT_3_3];
