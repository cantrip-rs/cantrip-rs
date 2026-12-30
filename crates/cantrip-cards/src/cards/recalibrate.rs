use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. If you've discarded a card this turn, draw a card." The check is made on resolution,
/// after the creature has left (CR 608.2c); a card discarded earlier this turn, by any effect, counts (CR 701.9a).
fn return_target_creature_then_draw_if_you_discarded_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    if history::cards_discarded_this_turn(&*g, item.controller) > 0 {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_target_creature_then_draw_if_you_discarded_this_turn),
    ..oracle::RECALIBRATE
};
