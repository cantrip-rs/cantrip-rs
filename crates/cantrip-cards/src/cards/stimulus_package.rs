use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::tokens::{self, CITIZEN, TREASURE};
use cantrip_oracle as oracle;

/// "Sacrifice a Treasure: Create a 1/1 green and white Citizen creature token" (CR 111.4): the sacrifice is the cost, so an
/// activation with no Treasure to sacrifice is refused and makes no token.
fn citizen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &CITIZEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, tokens::create_two_treasures, "When this enchantment enters, create two Treasure tokens. (They're artifacts with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        ability(sacrifice(1, filters::treasure), citizen, "Sacrifice a Treasure: Create a 1/1 green and white Citizen creature token."),
    ],
    ..oracle::STIMULUS_PACKAGE
};

pub static EXTRA: &[&CardDef] = &[&TREASURE, &CITIZEN];
