use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Counter target spell." then "Amass Orcs 1." (CR 701.47a): the amass happens even when the target spell cannot be countered,
/// because this spell still resolves with its one target legal.
fn counter_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    amass_orcs::<1>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL], counter_then_amass),
    ..oracle::SARUMANS_TRICKERY
};
