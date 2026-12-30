use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "Create a 2/2 black Zombie creature token" (CR 111.1): one `tokens::ZOMBIE`, under the land's controller as it left the battlefield.
fn create_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        triggered(
            THIS_DIES,
            create_a_zombie,
            "When this land is put into a graveyard from the battlefield, create a 2/2 black Zombie creature token.",
        ),
    ],
    ..oracle::DUNES_OF_THE_DEAD
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
