use cantrip_api::*;
use cantrip_mechanics::{effects, fading};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(fading::enters::<2>),
    abilities: &[
        fading::upkeep("At the beginning of your upkeep, remove a fade counter from Rejuvenation Chamber. If you can't, sacrifice it."),
        ability(TAP, effects::gain_life_amount::<2>, "{T}: You gain 2 life."),
    ],
    ..oracle::REJUVENATION_CHAMBER
};
