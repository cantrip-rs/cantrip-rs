use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -1/-1 until end of turn. Tap that creature." (CR 611.2a, 701.26a, 608.2b): the -1/-1 is the first sentence,
/// the tap the next (CR 608.2c), both to the same target, and nothing happens if it is no longer a legal target as the spell resolves.
fn shrink_and_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-1, -1>(g, item)?;
    g.end_sentence();
    effects::tap_targets(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], shrink_and_tap), ..oracle::STABBING_PAIN };
