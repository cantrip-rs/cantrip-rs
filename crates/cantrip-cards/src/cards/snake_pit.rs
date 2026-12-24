use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, tokens, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("Snake", "create a 1/1 green Snake creature token?", "", "Create a Snake", "Don't");

/// "You may create a 1/1 green Snake creature token" (CR 111.1): the choice is asked as the trigger resolves (CR 608.2c).
fn maybe_a_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        tokens::create(g, item.controller, &tokens::SNAKE_1_1, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_blue_or_black_spell),
        maybe_a_snake,
        "Whenever an opponent casts a blue or black spell, you may create a 1/1 green Snake creature token.",
    )],
    ..oracle::SNAKE_PIT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_1_1];
