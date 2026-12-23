use cantrip_api::*;
use cantrip_mechanics::{effects, embalm, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_TARGET, triggers::this_becomes_the_target_of_a_spell),
            effects::sacrifice_self,
            "When this creature becomes the target of a spell, sacrifice it.",
        ),
        embalm::ability(
            mana("{3}{U}"),
            "Embalm {3}{U} ({3}{U}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Illusion Warrior with no mana cost. Embalm only as a sorcery.)",
        ),
    ],
    ..oracle::LABYRINTH_GUARDIAN
};
