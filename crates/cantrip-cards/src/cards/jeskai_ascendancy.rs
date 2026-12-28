use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::NONCREATURE_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(NONCREATURE_SPELL_YOU_CAST, effects::creatures_you_control_get_and_untap::<1, 1>, "Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn. Untap those creatures."),
        triggered(NONCREATURE_SPELL_YOU_CAST, effects::may_draw_then_discard, "Whenever you cast a noncreature spell, you may draw a card. If you do, discard a card."),
    ],
    ..oracle::JESKAI_ASCENDANCY
};
