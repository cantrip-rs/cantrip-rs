use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// Count the other attacking Aurochs as the ability resolves (CR 608.2h, 611.2c).
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::source_gets_plus_one_for_each_other_attacking_subtype(g, item, Subtype::Aurochs)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Aurochs.",
    )],
    ..oracle::AUROCHS
};
