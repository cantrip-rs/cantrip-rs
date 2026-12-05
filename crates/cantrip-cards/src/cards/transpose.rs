use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_hand, effects, tokens};
use cantrip_oracle as oracle;

/// "Draw a card, then discard a card. You lose 1 life. If this spell was cast from your hand, create a 0/1 black Wizard creature
/// token with 'Whenever you cast a noncreature spell, this token deals 1 damage to each opponent.'" (CR 608.2c): in the order
/// written. "Your hand" is the hand of the spell's controller as it resolves (CR 109.5), so a copy, or the card cast again from
/// exile by rebound, makes no token.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::loot_discarding(g, item.controller, item.object)?;
    g.lose_life(item.controller, 1);
    if cast_from_your_hand(&*g, item.object, item.controller) {
        tokens::create(g, item.controller, &tokens::WIZARD, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), rebound: true, ..oracle::TRANSPOSE };

pub static EXTRA: &[&CardDef] = &[&tokens::WIZARD];
