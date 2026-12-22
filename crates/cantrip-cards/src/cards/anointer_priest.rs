use cantrip_api::*;
use cantrip_mechanics::{effects, embalm, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_token_you_control_enters),
            |g, item| effects::gain_life(g, item, 1),
            "Whenever a creature token you control enters, you gain 1 life.",
        ),
        embalm::ability(
            mana("{3}{W}"),
            "Embalm {3}{W} ({3}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Human Cleric with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::ANOINTER_PRIEST
};
