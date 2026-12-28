use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        statics::plus_per_aura_attached::<2, 2>,
        "This creature gets +2/+2 for each Aura attached to it.",
    )],
    // "Whenever you cast an Aura spell, you may draw a card." Any Aura spell, whatever it enchants (the ruling).
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Aura) }>),
        effects::may_draw_a_card,
        "Whenever you cast an Aura spell, you may draw a card.",
    )],
    ..oracle::KOR_SPIRITDANCER
};
