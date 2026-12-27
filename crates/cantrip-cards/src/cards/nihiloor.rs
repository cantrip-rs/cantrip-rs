use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, targets, triggers};
use cantrip_oracle as oracle;

/// "For each opponent, tap up to one untapped creature you control." (CR 608.2c-d, 701.26a): one is chosen for each opponent in turn
/// order, no creature twice, and they are tapped together (the ruling). "When you do" (CR 603.12) is an ability for each creature
/// tapped, about that creature, and `delayed` has one for each seat, whose targets are that player's.
fn tap_one_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let mut tapped: Vec<(PlayerId, ObjectId)> = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let untapped: Vec<ObjectId> = g
            .permanents_of(you)
            .into_iter()
            .filter(|&id| !g.obj(id).tapped && g.chars(id).is(CardType::Creature) && !tapped.iter().any(|&(_, chosen)| chosen == id))
            .collect();
        let chosen = choose::select(g, you, item.object, Purpose::Tap, untapped, select::creature_permanents(select::up_to(1)))?;
        tapped.extend(chosen.first().map(|&creature| (opponent, creature)));
        Ok(())
    })?;
    let creatures: Vec<ObjectId> = tapped.iter().map(|&(_, creature)| creature).collect();
    g.tap_together(&creatures);
    let card = g.card_id(&CARD);
    for (opponent, creature) in tapped {
        if g.obj(creature).tapped {
            g.reflexive_trigger(item.object, you, AbilityRef::delayed(card, opponent.0), Target::Object(creature));
        }
    }
    Ok(())
}

/// "Target creature that player controls with power less than or equal to the tapped creature's power" (CR 115.1, 608.2b): the player
/// in `SEAT`, and the tapped creature's power as it is, or as it last was on the battlefield (CR 608.2h).
fn no_more_power_than_the_tapped_creature<const SEAT: u8>(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let (Target::Object(id), Target::Object(tapped)) = (t, q.event_subject()) else { return false };
    targets::creature_filter(q, asker, t)
        && q.controller(id) == PlayerId(SEAT)
        && q.chars(id).power.is_some_and(|power| power <= targets::power_or_last_known(q, tapped))
}

const fn when_you_do<const SEAT: u8>() -> AbilityDef {
    delayed_trigger(
        effects::gain_control_of_target_while_you_control_source,
        "When you do, gain control of target creature that player controls with power less than or equal to the tapped creature's power for as long as you control Nihiloor.",
    )
    .targets(const { &[target(no_more_power_than_the_tapped_creature::<SEAT>)] })
}

const WHEN_YOU_DO: [AbilityDef; MAX_SEATS] = [
    when_you_do::<0>(),
    when_you_do::<1>(),
    when_you_do::<2>(),
    when_you_do::<3>(),
    when_you_do::<4>(),
    when_you_do::<5>(),
    when_you_do::<6>(),
    when_you_do::<7>(),
];

/// "Whenever you attack with a creature an opponent owns" (CR 108.3, 508.1m), once for each such creature, about its owner.
fn you_attack_with_an_opponents_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = event else { return None };
    let owner = q.obj(*attacker).owner;
    if q.controller(*attacker) != me.controller || !q.state().opponents(me.controller).any(|opponent| opponent == owner) {
        return None;
    }
    Fired::about(Target::Player(owner))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tap_one_for_each_opponent,
            "When Nihiloor enters, for each opponent, tap up to one untapped creature you control. When you do, gain control of target creature that player controls with power less than or equal to the tapped creature's power for as long as you control Nihiloor.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, you_attack_with_an_opponents_creature),
            effects::that_player_loses_life_you_gain_life::<2>,
            "Whenever you attack with a creature an opponent owns, you gain 2 life and that player loses 2 life.",
        ),
    ],
    delayed: &WHEN_YOU_DO,
    ..oracle::NIHILOOR
};
