use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}"), effects::return_this_to_hand, "{2}{G}: Return this card from your graveyard to your hand. Activate only if you control a Vivien planeswalker.")
        .from(ZoneKind::Graveyard)
        // "A Vivien planeswalker" is a permanent with the planeswalker type Vivien (CR 205.3j), whatever its name is.
        .condition(statics::you_control_a::<{ lands::sub(Subtype::Vivien) }>)],
    ..oracle::VIVIENS_JAGUAR
};
