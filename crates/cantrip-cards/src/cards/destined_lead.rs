use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+0 and gains indestructible until end of turn." (CR 611.2a, 702.12).
pub static DESTINED: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_indestructible::<1, 0>),
    ..oracle::DESTINED
};

/// "All creatures able to block target creature this turn do so." (CR 509.1c, 611.2c): the shared rule with Armed // Dangerous's Dangerous.
/// Aftermath (CR 702.127): cast only from a graveyard, then exiled.
pub static LEAD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], combat::all_creatures_able_to_block_target_do_so),
    lasting_rules: &[combat::ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO],
    ..oracle::LEAD
};

pub static CARD: CardDef = CardDef {
    split: Some((&DESTINED, &LEAD)),
    ..oracle::DESTINED_LEAD
};

pub static EXTRA: &[&CardDef] = &[&DESTINED, &LEAD];
