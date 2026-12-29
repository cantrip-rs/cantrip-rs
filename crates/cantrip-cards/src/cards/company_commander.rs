use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a number of 1/1 white Soldier creature tokens equal to the number of opponents you have." (CR 608.2h, 800.4a): the
/// opponents still in the game, counted as the ability resolves.
fn a_soldier_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::SOLDIER, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            a_soldier_for_each_opponent,
            "Command Section \u{2014} When this creature enters, create a number of 1/1 white Soldier creature tokens equal to the number of opponents you have.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
            "Bring it Down! \u{2014} Whenever this creature attacks, creatures you control gain deathtouch until end of turn.",
        ),
    ],
    ..oracle::COMPANY_COMMANDER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
