use cantrip_api::*;
use cantrip_mechanics::{lands, regenerate, statics, targets};
use cantrip_oracle as oracle;

/// "Another target Goblin" (CR 115.1, 205.3m): a permanent that is a Goblin as the layers make it, of any controller, other than
/// this creature. It need not be a creature.
fn another_goblin(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && targets::permanent_of_subtype::<{ lands::sub(Subtype::Goblin) }>(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Goblin) }>,
        statics::plus_pt::<1, 1>,
        "Other Goblin creatures you control get +1/+1.",
    )],
    abilities: &[ability(TAP, regenerate::target_effect, "{T}: Regenerate another target Goblin.").targets(&[target(another_goblin)])],
    ..oracle::MAD_AUNTIE
};
