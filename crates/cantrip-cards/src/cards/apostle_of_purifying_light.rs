use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::protection;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Black as u8 }>("Protection from black (This creature can't be blocked, targeted, dealt damage, enchanted, or equipped by anything black.)"),
    ],
    abilities: &[
        ability(cost("{2}"), effects::exile_first_target_with_this, "{2}: Exile target card from a graveyard.").targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::APOSTLE_OF_PURIFYING_LIGHT
};
