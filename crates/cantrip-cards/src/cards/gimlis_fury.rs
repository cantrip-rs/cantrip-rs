use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+2 until end of turn. If it's legendary, it also gains trample until end of turn." (CR 611.2a, 205.4a).
fn pump_and_trample_if_legendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_then_gains_if(g, item, (3, 2), |q, creature| q.chars(creature).supertypes.legendary, &[Keyword::Trample])
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], pump_and_trample_if_legendary), ..oracle::GIMLIS_FURY };
