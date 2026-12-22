use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{S}"), effects::this_cant_be_blocked_this_turn, "{1}{S}: This creature can't be blocked this turn.")],
    ..oracle::FROSTPEAK_YETI
};
