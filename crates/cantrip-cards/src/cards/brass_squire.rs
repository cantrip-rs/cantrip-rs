use cantrip_api::*;
use cantrip_mechanics::{attach::attach_first_target_to_second, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, attach_first_target_to_second, "{T}: Attach target Equipment you control to target creature you control.")
        .targets(&[targets::EQUIPMENT_YOU_CONTROL, targets::CREATURE_YOU_CONTROL])],
    ..oracle::BRASS_SQUIRE
};
