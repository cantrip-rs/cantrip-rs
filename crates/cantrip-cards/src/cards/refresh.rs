use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

/// "Regenerate target creature. Draw a card." (CR 701.19a, 121.1): the shield is made first, then the card is
/// drawn.
fn regenerate_target_creature_then_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target(g, item, 0);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], regenerate_target_creature_then_draw_a_card), ..oracle::REFRESH };
