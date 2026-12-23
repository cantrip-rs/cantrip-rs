use cantrip_api::*;
use cantrip_mechanics::{clash, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains protection from the color of your choice until end of turn. Clash with an opponent. If you win,
/// return Redeem the Lost to its owner's hand" (CR 702.16, 701.30, 400.3).
fn protect_and_clash(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_you_control_gains_protection_from_chosen_color(g, item)?;
    clash::return_this_spell_if_you_win(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL], protect_and_clash), ..oracle::REDEEM_THE_LOST };
