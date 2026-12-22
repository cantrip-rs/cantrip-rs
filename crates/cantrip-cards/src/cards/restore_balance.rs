use cantrip_api::*;
use cantrip_mechanics::{balance, suspend};
use cantrip_oracle as oracle;

/// "Each player chooses a number of lands they control equal to the number of lands controlled by the player who controls the
/// fewest, then sacrifices the rest. Players sacrifice creatures and discard cards the same way." The lands first, then the
/// creatures, then the hand, as the text gives them (CR 608.2c); each step is `balance::equalize`, as Balance's.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    balance::equalize(g, item.object, false, Some(CardType::Land))?;
    balance::equalize(g, item.object, false, Some(CardType::Creature))?;
    balance::equalize(g, item.object, true, None)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    abilities: &[suspend::ability(mana("{W}"), "Suspend 6\u{2014}{W}")],
    suspend: Some(SuspendDef { count: 6, cost: mana("{W}") }),
    ..oracle::RESTORE_BALANCE
};
