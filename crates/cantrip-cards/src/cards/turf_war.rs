use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Target land that player controls" (CR 115.1), the player being the opponent the slot is for.
fn land_the_slots_opponent_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id) && q.chars(id).is(CardType::Land))
}

/// "For each player, ... target land that player controls" (CR 601.2c, 603.3d): one slot for you and one for each opponent. None may be
/// left out, so with a player who controls no land the ability is removed from the stack and no land gets a counter, as the ruling of
/// 2018-07-13 on Vaevictis Asmadi, the Dire, says of the same wording: "If any player controls no permanents, Vaevictis's ability won't
/// have sufficient legal targets, so it's removed from the stack without any effect."
const YOURS: TargetSpec = targets::LAND_YOU_CONTROL.labelled("Land you control to put a contested counter on");
const FOR_EACH_OPPONENT: TargetSpec = target(land_the_slots_opponent_controls)
    .between(1, TargetSpec::EACH_OPPONENT)
    .labelled("Land {player} controls to put a contested counter on");

/// One counter on each land that is still a legal target, all at once (CR 608.2b, 122.6).
fn a_contested_counter_on_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = targets::legal_objects(g, item);
    effects::counters_on_each(g, &lands, CounterKind::Contested, 1);
    Ok(())
}

/// The lands `player` controls with one or more contested counters on them, whichever permanent or player put them there.
fn contested_lands(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    q.permanents_of(player).into_iter().filter(|&id| q.obj(id).counters(CounterKind::Contested) > 0 && q.chars(id).is(CardType::Land)).collect()
}

/// "Whenever a creature deals combat damage to a player, if that player controls one or more lands with contested counters on them"
/// (CR 510.2, 603.2c, 603.4): one trigger for each creature, whoever controls it. The subject is the creature and the player is
/// `data[1]`, for the "if" that is asked again as the ability resolves.
fn a_creature_damages_a_player_with_a_contested_land(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Damage { source: creature, target: Target::Player(player), amount, kind, .. }
            if kind.is_combat() && amount > 0 && q.chars(creature).is(CardType::Creature) && !contested_lands(q, player).is_empty() =>
        {
            Some(Fired { subject: Target::Object(creature), data: [0, u32::from(player.0)] })
        }
        _ => None,
    }
}

/// "That creature's controller gains control of one of those lands of their choice and untaps it" (CR 603.4, 608.2d, 613.1b, 701.26b):
/// the player who controls the creature now, or who last controlled it (CR 608.2h), chooses. The change of control has no end. Nothing
/// happens when the damaged player no longer controls such a land.
fn its_controller_takes_a_contested_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let lands = contested_lands(g, PlayerId(item.data[1] as u8));
    let taker = g.controller(creature);
    let one = select::cards(select::exactly(1)).called("land");
    if let Some(land) = choose::select(g, taker, item.object, Purpose::Choose, lands, one)?.into_iter().next() {
        g.gain_control(item.object, land, taker, Duration::Indefinite);
        g.untap(land);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            a_contested_counter_on_each,
            "When this enchantment enters, for each player, put a contested counter on target land that player controls.",
        )
        .targets(&[YOURS, FOR_EACH_OPPONENT]),
        triggered(
            when_asked(EventMask::DAMAGE, a_creature_damages_a_player_with_a_contested_land),
            its_controller_takes_a_contested_land,
            "Whenever a creature deals combat damage to a player, if that player controls one or more lands with contested counters on them, that creature's controller gains control of one of those lands of their choice and untaps it.",
        ),
    ],
    ..oracle::TURF_WAR
};
