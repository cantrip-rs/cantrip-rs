use cantrip_api::*;
use cantrip_mechanics::{effects, TAP_AN_UNTAPPED_CREATURE};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP_AN_UNTAPPED_CREATURE), |g, item| effects::gain_life(g, item, 2), "{2}, Tap an untapped creature you control: You gain 2 life. Activate only as a sorcery.")
        .sorcery_speed()],
    ..oracle::VOLRATHS_GARDENS
};
