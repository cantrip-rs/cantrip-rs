use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Another target Minotaur creature" (CR 115.1, 205.3m): a Minotaur creature under anyone's control, other than this one.
fn another_minotaur_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && targets::creature_of_subtype::<{ lands::sub(Subtype::Minotaur) }>(q, asker, t)
}

/// "{T}: Another target Minotaur creature gets +1/+1 until end of turn." (CR 602.2, 611.2a): the tap is the cost, and the
/// target must be a Minotaur other than this creature.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_creature_gets::<1, 1>, "{T}: Another target Minotaur creature gets +1/+1 until end of turn.")
        .targets(&[target(another_minotaur_creature)])],
    ..oracle::ANABA_ANCESTOR
};
