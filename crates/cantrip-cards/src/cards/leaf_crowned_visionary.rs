use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Elf) }>),
        |g, item| effects::may_pay_to_draw(g, item, cost("{G}")),
        "Whenever you cast an Elf spell, you may pay {G}. If you do, draw a card.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>,
        plus_pt::<1, 1>,
        "Other Elves you control get +1/+1.",
    )],
    ..oracle::LEAF_CROWNED_VISIONARY
};
