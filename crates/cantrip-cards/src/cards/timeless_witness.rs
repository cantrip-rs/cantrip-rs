use cantrip_api::*;
use cantrip_mechanics::{effects, eternalize, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target card from your graveyard to your hand.")
            .targets(&[targets::CARD_IN_YOUR_GRAVEYARD]),
        eternalize::ability(mana("{5}{G}{G}"), "Eternalize {5}{G}{G} ({5}{G}{G}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Human Shaman with no mana cost. Eternalize only as a sorcery.)"),
    ],
    ..oracle::TIMELESS_WITNESS
};
