use cantrip_api::*;
use cantrip_mechanics::{choose, creatures_you_control, tokens};
use cantrip_oracle as oracle;

/// "Choose an opponent. You and that player each create three 1/1 white Spirit creature tokens with flying. / Choose an opponent. You
/// gain 2 life for each creature you control and that player gains 2 life for each creature they control." (CR 608.2c-d): each opponent
/// is chosen as its instruction is followed, the same one or another (the rulings), and the creatures, the new Spirits among them, are
/// counted once the tokens are there.
fn offer(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if let Some(opponent) = choose::an_opponent(g, you, item.object, "CreateTokens", 3)? {
        tokens::you_and_each_create(g, &tokens::WHITE_FLYING_SPIRIT, you, &[opponent; 3])?;
        g.end_sentence();
    }
    let Some(opponent) = choose::an_opponent(g, you, item.object, "GainLife", 2)? else { return Ok(()) };
    let life = [you, opponent].map(|player| (player, 2 * creatures_you_control(g, player) as i32));
    instruction(g, |g| {
        for (player, amount) in life {
            g.gain_life(player, amount);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], offer),
    ..oracle::BENEVOLENT_OFFERING
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
