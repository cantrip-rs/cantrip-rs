use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice a permanent that's one or more colors." (CR 608.2, 701.21a): a colorless permanent
/// is not a choice, the Construct itself among them, and with no coloured permanent nothing is sacrificed.
fn sacrifice_coloured_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| !c.colors.is_empty()).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        sacrifice_coloured_permanent,
        "When this creature enters, sacrifice a permanent that's one or more colors.",
    )],
    ..oracle::UGINS_CONSTRUCT
};
