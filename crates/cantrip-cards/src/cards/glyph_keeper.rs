use cantrip_api::*;
use cantrip_mechanics::{embalm, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_TARGET, triggers::first_targeting_each_turn).for_the_first_time(),
            triggers::counter_that_spell_or_ability,
            "Whenever this creature becomes the target of a spell or ability for the first time each turn, counter that spell or ability.",
        ),
        embalm::ability(
            mana("{5}{U}{U}"),
            "Embalm {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Sphinx with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::GLYPH_KEEPER
};
