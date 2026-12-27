use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOU_CAST_A_SPELL;
use cantrip_oracle as oracle;

/// The trigger resolves above the spell that caused it (CR 603.3), so the counters are added while that spell is still on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_CAST_A_SPELL,
        effects::proliferate,
        "Whenever you cast a spell, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
    )],
    ..oracle::INEXORABLE_TIDE
};
