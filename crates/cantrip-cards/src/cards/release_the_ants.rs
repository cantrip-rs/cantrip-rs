use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets};
use cantrip_oracle as oracle;

/// "Release the Ants deals 1 damage to any target. Clash with an opponent. If you win, return Release the Ants to its owner's hand."
/// (CR 120.3, 701.30): it goes to the hand as it resolves, never to the graveyard.
fn damage_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<1>(g, item)?;
    clash::return_this_spell_if_you_win(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], damage_and_clash), ..oracle::RELEASE_THE_ANTS };
