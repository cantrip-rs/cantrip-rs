use cantrip_api::*;
use cantrip_mechanics::{blitz, combat, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a tapped and attacking 1/1 red Devil creature token with ..." (CR 508.4): its controller chooses what it attacks.
fn create_an_attacking_devil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let devil = g.card_id(&tokens::DEVIL);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, devil, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            create_an_attacking_devil,
            "Whenever this creature attacks, create a tapped and attacking 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\"",
        ),
    ],
    ways: &[blitz::way(mana("{3}{R}"), "Blitz {3}{R}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::PUGNACIOUS_PUGILIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEVIL];
