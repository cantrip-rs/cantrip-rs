use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent attacks a planeswalker you control with one or more creatures" (CR 508.1m, 603.2): once for each such
/// planeswalker an opponent attacks, however many of their creatures attack it (the ruling) - the declaration's first creature
/// attacking that planeswalker is the event. The ability is about the attacking player ("that player").
fn an_opponent_attacks_a_planeswalker_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, defender: Target::Object(attacked), .. } = event else { return None };
    let player = q.controller(*attacker);
    let theirs = q.state().opponents(me.controller).any(|o| o == player);
    let your_planeswalker = q.controller(*attacked) == me.controller && q.chars(*attacked).is(CardType::Planeswalker);
    let first = q.state().attackers.iter().find(|a| a.target == Target::Object(*attacked)).is_some_and(|a| a.id == *attacker);
    if theirs && your_planeswalker && first { Fired::about(Target::Player(player)) } else { None }
}

/// "Oath of Kaya deals 2 damage to that player and you gain 2 life" (CR 608.2c): in that order.
fn two_damage_to_that_player_and_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)?;
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| effects::damage_target_and_gain_life(g, item, 3, 3),
            "When Oath of Kaya enters, it deals 3 damage to any target and you gain 3 life.",
        )
        .targets(&[targets::ANY]),
        triggered(
            when_asked(EventMask::ATTACKS, an_opponent_attacks_a_planeswalker_you_control),
            two_damage_to_that_player_and_gain_two,
            "Whenever an opponent attacks a planeswalker you control with one or more creatures, Oath of Kaya deals 2 damage to that player and you gain 2 life.",
        ),
    ],
    ..oracle::OATH_OF_KAYA
};
