use cantrip_api::*;
use cantrip_mechanics::regenerate;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(SACRIFICE_THIS, effect, "Sacrifice this creature: Regenerate target artifact.")
        .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::PTERON_GHOST
};
