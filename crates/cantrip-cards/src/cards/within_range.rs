use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, YOU_ATTACK};
use cantrip_mechanics::{mobilize, tokens};
use cantrip_oracle as oracle;

/// "When this enchantment enters, create two 1/1 red Warrior creature tokens" (CR 111.1): both are created together, as one event.
fn create_two_red_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &mobilize::WARRIOR, 2)?;
    Ok(())
}

/// "Whenever you attack, each opponent loses life equal to the number of creatures attacking them" (CR 119.3, 508.1m, 608.2h):
/// each opponent loses the number of creatures attacking that player as the ability resolves, counted from the attackers still
/// attacking it (a creature attacking a planeswalker does not count), and they lose together (CR 101.4).
fn each_opponent_loses_life_equal_to_creatures_attacking_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> = {
        let state = g.state();
        state
            .opponents(item.controller)
            .map(|opponent| (opponent, state.attackers.iter().filter(|a| a.target == Target::Player(opponent)).count() as i32))
            .collect()
    };
    g.lose_life_together(&losses);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&mobilize::WARRIOR];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_two_red_warriors, "When this enchantment enters, create two 1/1 red Warrior creature tokens."),
        triggered(
            YOU_ATTACK,
            each_opponent_loses_life_equal_to_creatures_attacking_them,
            "Whenever you attack, each opponent loses life equal to the number of creatures attacking them.",
        ),
    ],
    ..oracle::WITHIN_RANGE
};
