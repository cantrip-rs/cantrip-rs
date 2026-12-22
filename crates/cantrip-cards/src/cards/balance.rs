use cantrip_api::*;
use cantrip_mechanics::balance;
use cantrip_oracle as oracle;

/// Lands, then cards in hand, then creatures: each step is `balance::equalize`, the shared rule of Balance and Restore Balance.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    balance::equalize(g, item.object, false, Some(CardType::Land))?;
    balance::equalize(g, item.object, true, None)?;
    balance::equalize(g, item.object, false, Some(CardType::Creature))
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::BALANCE };
