use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, statics, untapped_you_control};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(tap_untapped(2, untapped_you_control::<{ card_types(&[CardType::Creature]) }>)),
        effects::draw_a_card,
        "{1}, Tap two untapped creatures you control: Draw a card.",
    )],
    skip_steps: &[SkipStep { applies: statics::skip_your_draw_step, step: Step::Draw }],
    ..oracle::SYMBIOTIC_DEPLOYMENT
};
