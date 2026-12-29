use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Ferocious — If you control a creature with power 4 or greater, you may draw a
/// card. If you do, discard a card." (CR 207.2c, 400.3, 608.2b): ferocious is checked as this resolves (CR 608.2c), after the
/// creature has gone; the draw and discard are the same optional loot as the other cards that print it.
fn return_then_ferocious_loot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    if ferocious::you_control(g, item.controller) {
        g.end_sentence();
        effects::may_draw_then_discard(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], return_then_ferocious_loot), ..oracle::FORCE_AWAY };
