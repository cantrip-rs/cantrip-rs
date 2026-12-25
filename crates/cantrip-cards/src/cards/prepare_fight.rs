use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Untap target creature. It gets +2/+2 and gains lifelink until end of turn." (CR 701.26a, 611.2a, 702.15).
fn prepare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.untap(creature);
    }
    effects::target_creature_gets_and_gains_lifelink::<2, 2>(g, item)
}

pub static PREPARE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], prepare),
    ..oracle::PREPARE
};

pub static FIGHT: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], fight::first_target_fights_second),
    ..oracle::FIGHT
};

pub static CARD: CardDef = CardDef {
    split: Some((&PREPARE, &FIGHT)),
    ..oracle::PREPARE_FIGHT
};

pub static EXTRA: &[&CardDef] = &[&PREPARE, &FIGHT];
