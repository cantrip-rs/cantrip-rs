use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{1}{B}, Discard a card: Exile target card from a graveyard." (CR 602.2b: the discard is part of the activation cost; 701.9a)
        ability(cost("{1}{B}").and(discard_cards(1)), effects::exile_first_target, "{1}{B}, Discard a card: Exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
        // "{1}{B}, Sacrifice this enchantment: Exile target card from a graveyard." (CR 602.2b, with the sacrifice of 701.21a)
        ability(cost("{1}{B}").and(SACRIFICE_THIS), effects::exile_first_target, "{1}{B}, Sacrifice this enchantment: Exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::MORTIPHOBIA
};
