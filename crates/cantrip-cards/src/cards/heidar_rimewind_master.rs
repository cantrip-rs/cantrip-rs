use cantrip_api::*;
use cantrip_mechanics::{effects, snow, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}, {T}"), effects::return_first_target_to_hand, "{2}, {T}: Return target permanent to its owner's hand. Activate only if you control four or more snow permanents.")
            .targets(&[targets::PERMANENT])
            .condition(snow::four_or_more_snow_permanents),
    ],
    ..oracle::HEIDAR_RIMEWIND_MASTER
};
