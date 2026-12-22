use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}"), library::put_first_target_on_the_bottom, "{3}: Put target card from a graveyard on the bottom of its owner's library.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::REITO_LANTERN
};
