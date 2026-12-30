use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to your hand. Draw a card." (CR 608.2c, 121.1): the card returns first, then the
/// controller draws. Both happen once the spell resolves, which it does only while the target is still legal (CR 608.2b).
fn return_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_then_draw), ..oracle::RECOVER };
