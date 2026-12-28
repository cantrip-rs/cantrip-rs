use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this token becomes tapped, it deals 1 damage to target player." (CR 603.2e, 120.3a): a permanent that enters
/// tapped does not become tapped.
pub static ELEMENTAL: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_BECOMES_TAPPED, effects::damage_first_target::<1>, "Whenever this token becomes tapped, it deals 1 damage to target player.")
        .targets(&[targets::PLAYER])],
    text: "Whenever this token becomes tapped, it deals 1 damage to target player.",
    ..tokens::ELEMENTAL_1_1_RED
};

/// "Create X 1/1 red Elemental creature tokens ..." (CR 107.3m, 707.2): X as the permanent's spell was cast (0 if it wasn't
/// cast), all at once.
fn create_x_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).x;
    tokens::create(g, item.controller, &ELEMENTAL, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_x_elementals,
        "When this creature enters, create X 1/1 red Elemental creature tokens with \"Whenever this token becomes tapped, it deals 1 damage to target player.\"",
    )],
    ..oracle::WILDFIRE_AWAKENER
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
