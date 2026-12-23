use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}").and(TAP),
        effects::gain_life_amount::<4>,
        "{3}{G}, {T}: You gain 4 life. Activate only if you control a Yanggu planeswalker.",
    )
    // "A Yanggu planeswalker" is a permanent with the planeswalker type Yanggu (CR 205.3j), whatever its name is.
    .condition(statics::you_control_a::<{ lands::sub(Subtype::Yanggu) }>)],
    ..oracle::SACRED_WHITE_DEER
};
