use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::enters_or_you_cast_a_spell_with_mana_value_at_least::<5>(),
        |g, item| effects::draw(g, item, 1),
        "When this enchantment enters and whenever you cast a spell with mana value 5 or greater, draw a card.",
    )],
    ..oracle::UP_THE_BEANSTALK
};
