use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Shuffle your library" (CR 701.24a): the library of the ability's controller.
fn shuffle_your_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.shuffle(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}").and(TAP), shuffle_your_library, "{2}, {T}: Shuffle your library.")],
    ..oracle::MYR_MINDSERVANT
};
