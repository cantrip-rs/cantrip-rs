use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Tap up to two target creatures. Those creatures don't untap during their controller's next untap step. Scry 1." (CR 701.26a, 502.3,
/// 701.22): with no target chosen it only scries; with every chosen target illegal it does not resolve (CR 608.2b).
fn tap_and_hold_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::tap_and_keep_tapped(g, item)?;
    g.end_sentence();
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE.between(0, 2)], tap_and_hold_then_scry), ..oracle::SUDDEN_STORM };
