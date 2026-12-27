use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 3), "When this enchantment enters, draw three cards."),
        triggered(triggers::YOU_CAST_A_SPELL, effects::you_lose_life::<1>, "Whenever you cast a spell, you lose 1 life."),
        triggered(
            triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY,
            effects::sacrifice_self,
            "When this enchantment becomes the target of a spell or ability, sacrifice it.",
        ),
    ],
    ..oracle::TREACHEROUS_BLESSING
};
