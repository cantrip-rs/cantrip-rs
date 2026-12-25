use cantrip_api::*;
use cantrip_mechanics::{evoke, tokens, triggers::THIS_LEAVES};
use cantrip_oracle as oracle;

/// "When this creature leaves the battlefield, create a 4/4 green Elemental creature token" (CR 111.1, 603.10a).
fn create_a_4_4_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_sized(g, item.object, item.controller, &tokens::ELEMENTAL_X_X_GREEN, (4, 4), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[evoke::way(Cost::mana(mana("{4}{G}")), "Evoke {4}{G}")],
    abilities: &[
        evoke::sacrifice_trigger("When Walker of the Grove enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_LEAVES, create_a_4_4_elemental, "When this creature leaves the battlefield, create a 4/4 green Elemental creature token."),
    ],
    ..oracle::WALKER_OF_THE_GROVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_X_X_GREEN];
