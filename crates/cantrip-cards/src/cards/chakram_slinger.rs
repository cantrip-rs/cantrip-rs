use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Chakram Retriever", "Partner with Chakram Retriever (When this creature enters, target player may put Chakram Retriever into their hand from their library, then shuffle.)"),
        ability(cost("{R}").and(TAP), effects::damage_first_target::<2>, "{R}, {T}: This creature deals 2 damage to target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::CHAKRAM_SLINGER
};
