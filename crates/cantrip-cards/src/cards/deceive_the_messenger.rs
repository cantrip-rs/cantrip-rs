use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-0 until end of turn." then "Amass Orcs 1." (CR 611.2a, 701.47a).
fn shrink_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-3, 0>(g, item)?;
    amass_orcs::<1>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], shrink_then_amass),
    ..oracle::DECEIVE_THE_MESSENGER
};
