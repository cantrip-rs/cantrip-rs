use cantrip_api::*;
use cantrip_mechanics::{statics, triggers};
use cantrip_oracle as oracle;

/// "you and that player each gain that much life" (CR 119.3, 510.2): the damage amount frozen on the trigger (`data[0]`, the
/// combat damage the creature dealt, CR 608.2h) goes to the ability's controller and to the player it dealt it to, the subject,
/// at once. A player who is both gains twice that much, as one gain (the 2020-09-25 ruling).
fn you_and_that_player_gain_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(that_player) = item.subject else { return Ok(()) };
    let amount = item.data[0] as i32;
    if that_player == item.controller {
        g.gain_life(that_player, amount.saturating_mul(2));
    } else {
        g.together(&[Together::Life { player: item.controller, amount }, Together::Life { player: that_player, amount }]);
    }
    Ok(())
}

/// "if you have at least 15 life more than your starting life total" (CR 603.4, 119.3): an intervening "if", judged as the end
/// step begins and again as the ability resolves.
fn at_least_fifteen_above_starting_life(q: &dyn Query, asker: &Asker) -> bool {
    statics::player_life_above_starting_life(q.state(), asker.controller) >= 15
}

/// "each player this creature attacked this turn loses the game" (CR 508.1): the players the Angel's own attack
/// declarations named this turn, each once, read from the history as the ability resolves.
fn each_player_it_attacked_this_turn_loses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut attacked: Vec<PlayerId> = Vec::new();
    for record in g.history().this_turn() {
        if let Event::Attacks { attacker, defender: Target::Player(p), .. } = record.event {
            if attacker == item.object && !attacked.contains(&p) {
                attacked.push(p);
            }
        }
    }
    for player in attacked {
        g.lose_game(player);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player_for_amount),
            you_and_that_player_gain_that_much,
            "Whenever a creature you control deals combat damage to a player, you and that player each gain that much life.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            each_player_it_attacked_this_turn_loses,
            "At the beginning of your end step, if you have at least 15 life more than your starting life total, each player this creature attacked this turn loses the game.",
        )
        .condition(at_least_fifteen_above_starting_life),
    ],
    ..oracle::ANGEL_OF_DESTINY
};
