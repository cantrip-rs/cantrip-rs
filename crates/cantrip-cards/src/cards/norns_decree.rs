use cantrip_api::*;
use cantrip_mechanics::{effects, poison, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more creatures an opponent controls deal combat damage to you" (CR 510.2, 603.2c): one such creature's damage. The
/// opponent is the subject ("that opponent") and `data[1]`, so each opponent's creatures are a batch of their own
/// (`batch_by_data`): one trigger for each opponent, however many of their creatures dealt the damage.
fn opponent_creature_deals_combat_damage_to_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let creature = triggers::creature_deals_combat_damage_to_you(q, me, event)?.subject.object()?;
    let opponent = q.state().opponents(me.controller).find(|&o| o == q.controller(creature))?;
    Some(Fired { subject: Target::Player(opponent), data: [0, u32::from(opponent.0)] })
}

/// "If one or more players being attacked are poisoned" (CR 603.4, 104.3d): asked as attackers are declared and again as the ability
/// resolves. A poisoned player whose planeswalker or battle is attacked is not being attacked.
fn a_poisoned_player_is_being_attacked(q: &dyn Query, _: &Asker) -> bool {
    q.state().attackers.iter().any(|attacker| attacker.target.player().is_some_and(|player| q.state().player(player).poison() > 0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, opponent_creature_deals_combat_damage_to_you),
            poison::give::<1>,
            "Whenever one or more creatures an opponent controls deal combat damage to you, that opponent gets a poison counter.",
        )
        .once_per_batch()
        .batch_by_data(),
        triggered(
            triggers::A_PLAYER_ATTACKS,
            effects::that_player_draws_an_additional_card,
            "Whenever a player attacks, if one or more players being attacked are poisoned, the attacking player draws a card.",
        )
        .condition(a_poisoned_player_is_being_attacked),
    ],
    ..oracle::NORNS_DECREE
};
