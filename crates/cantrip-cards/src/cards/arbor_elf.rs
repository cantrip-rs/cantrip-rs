use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Forest" (CR 115.1, 205.3i): a permanent with the land type, as the text of this card names it (CR 612.2).
fn forest(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Forest])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::untap_targets, "{T}: Untap target Forest.").targets(&[target(forest)])],
    ..oracle::ARBOR_ELF
};
