use cantrip_api::*;
use cantrip_mechanics::{mana, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this land enters, create a 0/1 green Plant creature token." (CR 111.1)
fn create_a_plant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PLANT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(THIS_ENTERS, create_a_plant, "When this land enters, create a 0/1 green Plant creature token."),
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
    ],
    ..oracle::KHALNI_GARDEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLANT];
