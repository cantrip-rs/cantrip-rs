use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Destroy target black creature." (CR 602.2, 701.8, 701.21a): the sacrifice is paid as the ability is
/// activated; the target is a black creature, whoever controls it (CR 105.2). Flying is the card's keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::destroy_first_target, "Sacrifice this creature: Destroy target black creature.")
        .targets(&[targets::creature_of_color::<{ Color::Black as u8 }>()])],
    ..oracle::DARAJA_GRIFFIN
};
