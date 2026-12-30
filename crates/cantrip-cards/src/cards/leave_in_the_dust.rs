use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand. Draw a card." (CR 400.3, 608.2c). The draw follows the return, and a spell
/// whose only target has become illegal does nothing (CR 608.2b).
fn return_it_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], return_it_then_draw),
    ..oracle::LEAVE_IN_THE_DUST
};
