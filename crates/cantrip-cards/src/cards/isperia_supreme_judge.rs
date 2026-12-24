use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
        effects::may_draw_a_card,
        "Whenever a creature attacks you or a planeswalker you control, you may draw a card.",
    )],
    ..oracle::ISPERIA_SUPREME_JUDGE
};
