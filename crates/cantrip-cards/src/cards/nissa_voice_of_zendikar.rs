use cantrip_api::*;
use cantrip_mechanics::{effects, lands_you_control, tokens};
use cantrip_oracle as oracle;

/// "+1: Create a 0/1 green Plant creature token." (CR 111.1)
fn plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PLANT, 1)?;
    Ok(())
}

/// "−7: You gain X life and draw X cards, where X is the number of lands you control." (CR 608.2h): X is counted once, as the
/// ability resolves.
fn minus_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = lands_you_control(g, item.controller);
    g.gain_life(item.controller, x as i32);
    g.draw(item.controller, x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), plus_one, "+1: Create a 0/1 green Plant creature token."),
        ability(loyalty(-2), effects::plus_one_counter_on_each_creature_you_control, "\u{2212}2: Put a +1/+1 counter on each creature you control."),
        ability(loyalty(-7), minus_seven, "\u{2212}7: You gain X life and draw X cards, where X is the number of lands you control."),
    ],
    ..oracle::NISSA_VOICE_OF_ZENDIKAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLANT];
