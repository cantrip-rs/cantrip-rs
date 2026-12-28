use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This artifact deals 1 damage to any target. Sacrifice this artifact." (CR 120.3, 701.21a): two sentences, carried out in order.
/// With its one target no longer legal the ability doesn't resolve (CR 608.2b), and the artifact stays.
fn one_damage_then_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<1>(g, item)?;
    g.end_sentence();
    effects::sacrifice_self(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}"),
        one_damage_then_sacrifice,
        "{2}: This artifact deals 1 damage to any target. Sacrifice this artifact.",
    )
    .targets(&[targets::ANY])],
    ..oracle::GOBLIN_CANNON
};
