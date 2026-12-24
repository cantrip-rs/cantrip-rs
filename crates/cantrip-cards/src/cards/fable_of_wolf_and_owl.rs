use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const ASK_WOLF: Question = Question::new(
    "CreateWolf",
    "create a 2/2 green Wolf creature token?",
    "A 2/2 green Wolf creature token",
    "Create a Wolf",
    "Don't",
);

const ASK_BIRD: Question = Question::new(
    "CreateBird",
    "create a 1/1 blue Bird creature token with flying?",
    "A 1/1 blue Bird creature token with flying",
    "Create a Bird",
    "Don't",
);

/// "you may create a 2/2 green Wolf creature token." (CR 603.5, 608.2d, 701.7a): its controller chooses as the ability resolves.
fn may_create_a_wolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK_WOLF))? {
        tokens::create(g, item.controller, &tokens::WOLF, 1)?;
    }
    Ok(())
}

/// "you may create a 1/1 blue Bird creature token with flying." (CR 603.5, 608.2d, 701.7a): its controller chooses as the ability
/// resolves.
fn may_create_a_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK_BIRD))? {
        tokens::create(g, item.controller, &tokens::BLUE_BIRD_1_1, 1)?;
    }
    Ok(())
}

/// Each ability is its own trigger of one spell cast (CR 603.2c, 601.2i): a spell of both colors triggers both. The color is the
/// spell's as it stands on the stack, read through the words of this enchantment's text (CR 612.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Green as u8 }>),
            may_create_a_wolf,
            "Whenever you cast a green spell, you may create a 2/2 green Wolf creature token.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Blue as u8 }>),
            may_create_a_bird,
            "Whenever you cast a blue spell, you may create a 1/1 blue Bird creature token with flying.",
        ),
    ],
    ..oracle::FABLE_OF_WOLF_AND_OWL
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF, &tokens::BLUE_BIRD_1_1];
