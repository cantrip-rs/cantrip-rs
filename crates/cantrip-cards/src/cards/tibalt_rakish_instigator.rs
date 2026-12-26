use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

fn create_a_devil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DEVIL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[statics::opponents_cant_gain_life],
    abilities: &[ability(
        loyalty(-2),
        create_a_devil,
        "\u{2212}2: Create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\"",
    )],
    ..oracle::TIBALT_RAKISH_INSTIGATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEVIL];
