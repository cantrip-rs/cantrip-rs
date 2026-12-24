use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, opening_hand, tokens, triggers};
use cantrip_oracle as oracle;

fn create_a_goblin(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOBLIN_HASTE, 1)?;
    Ok(())
}

/// X is counted as the ability resolves (CR 608.2h), the Chancellor itself among the creatures if it is still there (the ruling).
fn a_goblin_for_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = creatures_you_control(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOBLIN_HASTE, x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    opening_reveal: Some(opening_hand::at_the_first_upkeep),
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        a_goblin_for_each_creature,
        "When this creature enters, create X 1/1 red Phyrexian Goblin creature tokens with haste, where X is the number of creatures you control.",
    )],
    delayed: &[delayed_trigger(
        create_a_goblin,
        "at the beginning of the first upkeep, create a 1/1 red Phyrexian Goblin creature token with haste.",
    )],
    ..oracle::CHANCELLOR_OF_THE_FORGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOBLIN_HASTE];
