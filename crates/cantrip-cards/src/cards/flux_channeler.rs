use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::noncreature_spell_you_cast;
use cantrip_oracle as oracle;

/// The trigger resolves above the spell that caused it (CR 603.3), so it resolves even if that spell is countered.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast),
        effects::proliferate,
        "Whenever you cast a noncreature spell, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
    )],
    ..oracle::FLUX_CHANNELER
};
