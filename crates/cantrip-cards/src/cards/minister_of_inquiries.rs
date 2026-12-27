use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_get_energy::<2>, "When this creature enters, you get {E}{E} (two energy counters)."),
        ability(TAP.and(Cost::pay_energy(1)), effects::target_player_mills::<3>, "{T}, Pay {E}: Target player mills three cards.").targets(&[targets::PLAYER]),
    ],
    ..oracle::MINISTER_OF_INQUIRIES
};
