use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. If it's an artifact creature, it gains indestructible until end of turn." (CR 611.2a,
/// 702.12b): the target is a creature, so what is left to ask is whether it is an artifact.
fn pump_and_indestructible_if_artifact_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_then_gains_if(g, item, (2, 2), |q, creature| q.chars(creature).is(CardType::Artifact), &[Keyword::Indestructible])
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_and_indestructible_if_artifact_creature), ..oracle::BUILT_TO_LAST };
