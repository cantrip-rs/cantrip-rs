use cantrip_api::*;
use cantrip_mechanics::{effects, eternalize};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{U}"),
            effects::this_gets::<1, -1>,
            "{U}: This creature gets +1/-1 until end of turn.",
        ),
        eternalize::ability_discarding_a_card(
            mana("{3}{U}{U}"),
            "Eternalize—{3}{U}{U}, Discard a card. ({3}{U}{U}, Discard a card, Exile this card from your graveyard: Create a token that's a copy of it, except it's a 4/4 black Zombie Snake Warrior with no mana cost. Eternalize only as a sorcery.)",
        ),
    ],
    ..oracle::SINUOUS_STRIKER
};
