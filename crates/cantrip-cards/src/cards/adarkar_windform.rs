use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{S}"), effects::first_target_loses_flying, "{1}{S}: Target creature loses flying until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::ADARKAR_WINDFORM
};
