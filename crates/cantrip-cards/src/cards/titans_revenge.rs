use cantrip_api::*;
use cantrip_mechanics::{clash, damage_target, targets};
use cantrip_oracle as oracle;

/// "Titan's Revenge deals X damage to any target. Clash with an opponent. If you win, return Titan's Revenge to its owner's hand"
/// (CR 120.3, 107.3a, 701.30): the damage is the X announced for the spell, dealt first; the clash then decides whether it returns.
fn damage_x_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, u32::from(item.x));
    clash::return_this_spell_if_you_win(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ANY], damage_x_and_clash), ..oracle::TITANS_REVENGE };
