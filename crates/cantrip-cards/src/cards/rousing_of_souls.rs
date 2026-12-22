use cantrip_api::*;
use cantrip_mechanics::{effects, parley, tokens};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each nonland card revealed this way, you create a 1/1 white Spirit
/// creature token with flying. Then each player draws a card."
fn parley_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland = parley::reveal_counting_nonland(g);
    tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, nonland)?;
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], parley_spirits), ..oracle::ROUSING_OF_SOULS };

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
