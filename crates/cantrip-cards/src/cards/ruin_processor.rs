use cantrip_api::*;
use cantrip_mechanics::{processors::may_process_a_card, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "You may put a card an opponent owns from exile into that player's graveyard. If you do, you gain 5 life." (CR 608.2c)
fn process_for_five_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if may_process_a_card(g, item)? {
        g.gain_life(item.controller, 5);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CAST_THIS_SPELL,
        process_for_five_life,
        "When you cast this spell, you may put a card an opponent owns from exile into that player's graveyard. If you do, you gain 5 life.",
    )],
    ..oracle::RUIN_PROCESSOR
};
