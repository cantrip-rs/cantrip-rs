use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Draw a card." (CR 701.21a, 121.1): the sacrifice is the whole cost, with no tap.
fn sacrifice_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(SACRIFICE_THIS, sacrifice_and_draw, "Sacrifice this creature: Draw a card."),
    ],
    ..oracle::ALCHEMISTS_APPRENTICE
};
