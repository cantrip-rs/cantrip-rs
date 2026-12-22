use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURE_EXILED_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static GALLIFREY_FALLS: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_exile_those_that_would_die::<4>),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::GALLIFREY_FALLS
};

/// "Any number of target creatures you control phase out." (CR 702.26a, 115.1a, 608.2b): the targets still legal as it resolves phase out.
fn no_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.phase_out(&targets::legal_objects(g, item));
    Ok(())
}

pub static NO_MORE: CardDef = CardDef { spell: spell(&[targets::CREATURE_YOU_CONTROL.between(0, TargetSpec::ANY_NUMBER)], no_more), ..oracle::NO_MORE };

pub static CARD: CardDef = CardDef { split: Some((&GALLIFREY_FALLS, &NO_MORE)), fuse: true, ..oracle::GALLIFREY_FALLS_NO_MORE };

pub static EXTRA: &[&CardDef] = &[&GALLIFREY_FALLS, &NO_MORE];
