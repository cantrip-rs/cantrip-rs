use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::enters_or_you_cast_a_spell_with_mana_value_at_least::<4>(),
        |g, item| effects::may_discard_to_draw(g, item, 1),
        "When this creature enters and whenever you cast a spell with mana value 4 or greater, you may discard a card. If you do, draw a card.",
    )],
    ..oracle::FLARING_CINDER
};
