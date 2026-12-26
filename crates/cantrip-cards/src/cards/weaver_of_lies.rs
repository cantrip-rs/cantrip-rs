use cantrip_api::*;
use cantrip_mechanics::{morph, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creatures with morph abilities other than this creature" (CR 115.1, 702.37).
fn other_creature_with_a_morph_ability(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && morph::creature_with_a_morph_ability(q, asker, t)
}

/// "Turn any number of target creatures ... face down" (CR 608.2b, 708.2a): those still legal, together.
fn turn_them_face_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    morph::turn_face_down(g, &creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{U}")), "Morph {4}{U}")],
    abilities: &[triggered(
        triggers::THIS_TURNED_FACE_UP,
        turn_them_face_down,
        "When this creature is turned face up, turn any number of target creatures with morph abilities other than this creature face down.",
    )
    .targets(&[target(other_creature_with_a_morph_ability).between(0, TargetSpec::ANY_NUMBER)])],
    ..oracle::WEAVER_OF_LIES
};
