use cantrip_api::*;
use cantrip_mechanics::{library, tokens};
use cantrip_oracle as oracle;

/// "Exile the top three cards of your library. Until the end of your next turn, you may play those cards. Create three Treasure
/// tokens." The exile and the Treasures are two parts of one resolution (CR 608.2c); the cards stay playable until the end of
/// your next turn (CR 611.2a).
fn exile_top_three_and_three_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_until_end_of_next_turn(g, item.controller, 3);
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 3, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_top_three_and_three_treasures),
    ..oracle::INSPIRED_TINKERING
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
