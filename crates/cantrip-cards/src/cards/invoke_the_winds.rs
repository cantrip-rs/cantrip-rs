use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target artifact or creature. Untap it." (CR 613.1b, 611.2a, 701.26b): control with no duration, then the untap of
/// the same permanent. If the target is no longer legal nothing happens (CR 608.2b).
fn take_and_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_and_untap(g, item, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_CREATURE], take_and_untap), ..oracle::INVOKE_THE_WINDS };
