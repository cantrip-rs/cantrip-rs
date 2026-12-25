use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "You may choose new targets for target spell." (CR 115.7d-f): its controller may leave any of the targets as they are, even
/// illegal ones, or change them to legal ones, only the final set being judged.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.choose_new_targets(item.target(0), item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::REDIRECT };
