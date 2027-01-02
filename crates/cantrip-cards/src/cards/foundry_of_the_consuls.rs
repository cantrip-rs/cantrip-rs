use cantrip_api::*;
use cantrip_mechanics::tokens::{self, THOPTER};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        // "{5}, {T}, Sacrifice this land: Create two 1/1 colorless Thopter artifact creature tokens with flying." The land
        // is sacrificed as part of the cost, so it is already gone when the two tokens are made under the activator's control.
        ability(
            cost("{5}").and(TAP).and(SACRIFICE_THIS),
            |g, item| {
                tokens::create(g, item.controller, &THOPTER, 2)?;
                Ok(())
            },
            "{5}, {T}, Sacrifice this land: Create two 1/1 colorless Thopter artifact creature tokens with flying.",
        ),
    ],
    ..oracle::FOUNDRY_OF_THE_CONSULS
};

pub static EXTRA: &[&CardDef] = &[&THOPTER];
