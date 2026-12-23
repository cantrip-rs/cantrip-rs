use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from a graveyard to its owner's hand. Clash with an opponent. If you win, return Revive the Fallen
/// to its owner's hand" (CR 400.3, 701.30): the target goes first, then the clash decides whether the spell returns.
fn return_creature_card_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    clash::return_this_spell_if_you_win(g, item)
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], return_creature_card_and_clash), ..oracle::REVIVE_THE_FALLEN };
