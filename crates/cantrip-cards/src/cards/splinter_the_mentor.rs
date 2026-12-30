use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Partner—Character select" is a rule of deck construction (CR 702.124), which the game does not check.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_nontoken_creature_you_control_leaves),
        tokens::create_mutagen,
        "Whenever Splinter or another nontoken creature you control leaves the battlefield, create a Mutagen token.",
    )],
    ..oracle::SPLINTER_THE_MENTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::MUTAGEN];
