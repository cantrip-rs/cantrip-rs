use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS,
        triggers::subject_gets::<3, 3>,
        "Whenever another creature you control enters, that creature gets +3/+3 until end of turn.",
    )],
    ..oracle::PRIMAL_FORCEMAGE
};
