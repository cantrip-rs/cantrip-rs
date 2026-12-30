use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When this artifact enters, create a Blood token." (CR 111.10g)
fn create_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_blood(g, item.controller)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_blood, "When this artifact enters, create a Blood token."),
        ability(
            cost("{3}{B}").and(TAP).and(SACRIFICE_THIS),
            effects::return_each_target_to_hand,
            "{3}{B}, {T}, Sacrifice this artifact: Return up to two target creature cards from your graveyard to your hand.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, 2)]),
    ],
    ..oracle::BLOOD_FOUNTAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
