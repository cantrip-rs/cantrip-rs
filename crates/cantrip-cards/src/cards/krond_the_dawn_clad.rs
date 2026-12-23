use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If it's enchanted" (CR 303.4b, 603.4): asked as Krond attacks and again as the ability resolves, of Krond as it last existed if it
/// has left the battlefield by then (CR 608.2h).
fn this_is_enchanted(q: &dyn Query, asker: &Asker) -> bool {
    q.battlefield_source_is_enchanted(asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::exile_first_target,
        "Whenever Krond attacks, if it's enchanted, exile target permanent.",
    )
    .condition(this_is_enchanted)
    .targets(&[targets::PERMANENT])],
    ..oracle::KROND_THE_DAWN_CLAD
};
