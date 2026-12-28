use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Two other target legendary creatures" (CR 115.1, 601.2c): `targets::LEGENDARY_CREATURE`, whoever controls it, other than
/// Ioreth.
fn other_legendary_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && (targets::LEGENDARY_CREATURE.filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::untap_targets, "{T}: Untap another target permanent.").targets(&[targets::OTHER_PERMANENT]),
        ability(TAP, effects::untap_targets, "{T}: Untap two other target legendary creatures.")
            .targets(&[target(other_legendary_creature).between(2, 2)]),
    ],
    ..oracle::IORETH_OF_THE_HEALING_HOUSE
};
