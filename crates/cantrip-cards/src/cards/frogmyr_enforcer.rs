use cantrip_api::*;
use cantrip_mechanics::affinity;
use cantrip_oracle as oracle;

// Prototype is the core's, read from the card's JSON (`"prototype"`): the prototype cost and P/T come with it, and affinity
// still applies to the prototyped spell (Scryfall's ruling).
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    ..oracle::FROGMYR_ENFORCER
};
