use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Merfolk) }>),
        tokens::create_hexproof_merfolk::<1>,
        "Whenever you cast a Merfolk spell, create a 1/1 blue Merfolk creature token with hexproof. (A creature with hexproof can't be the target of spells or abilities your opponents control.)",
    )],
    ..oracle::DEEPROOT_WATERS
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK_HEXPROOF];
