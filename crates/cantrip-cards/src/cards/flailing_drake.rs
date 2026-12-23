use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        triggers::subject_gets_plus_one,
        "Whenever this creature blocks or becomes blocked by a creature, that creature gets +1/+1 until end of turn.",
    )],
    ..oracle::FLAILING_DRAKE
};
