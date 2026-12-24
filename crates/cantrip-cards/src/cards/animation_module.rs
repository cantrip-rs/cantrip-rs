use cantrip_api::*;
use cantrip_mechanics::{choose, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on a permanent you control" (CR 122.6, 603.2c): put by anyone, onto a permanent
/// on the battlefield that this module's controller controls, once per event however many were put at once.
fn plus_one_counters_put_on_a_permanent_you_control(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::PlusOne, .. }
            if targets::permanent(q, *object) && q.controller(*object) == q.controller(source) =>
        {
            Fired::about(Target::Object(*object))
        }
        _ => None,
    }
}

static PAY_ONE_FOR_SERVO: Question = Question::new("Pay", "pay {cost} to create a 1/1 Servo?", "", "Pay {cost}", "Don't pay");

/// "You may pay {1}. If you do, create a 1/1 colorless Servo artifact creature token." (CR 608.2d, 118.12): asked as the
/// trigger resolves; its controller pays {1} to get the token.
fn may_pay_one_to_create_a_servo(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}"), &PAY_ONE_FOR_SERVO)? {
        tokens::create_a_servo(g, item)?;
    }
    Ok(())
}

/// "Target permanent or player" (CR 115.1): a permanent on the battlefield, or any player.
fn permanent_or_player(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::PERMANENT.filter)(q, asker, t) || (targets::PLAYER.filter)(q, asker, t)
}

/// The player counter kinds in the order the card's labels name them, with how many the player has of each.
fn player_counter_kinds(q: &dyn Query, player: PlayerId) -> Vec<(u8, u32)> {
    let p = q.state().player(player);
    [p.poison(), p.energy(), p.experience(), p.rad()].into_iter().enumerate().filter(|&(_, n)| n > 0).map(|(i, n)| (i as u8, n)).collect()
}

/// "{3}, {T}: Choose a counter on target permanent or player. Give that permanent or player another counter of that kind." (CR 122.1,
/// 608.2d): a permanent's kind is chosen among the counters it has; a player's among the poison, energy, experience and rad counters
/// it has, each then given one more of the same kind. A target with no counters gets nothing.
fn give_another_counter_of_a_chosen_kind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.state().target(item, 0) {
        Target::Object(object) => {
            if let Some(kind) = g.choose_counter_kind(item.controller, item.object, object)? {
                g.add_counters_by(item.controller, object, kind, 1);
            }
        }
        Target::Player(player) => {
            let kinds = player_counter_kinds(g, player);
            let Some(&(chosen, _)) = (match kinds.len() {
                0 => None,
                1 => kinds.first(),
                _ => {
                    let card = g.card_id(&CARD);
                    let labels = kinds.iter().map(|&(i, _)| Label::Card(card, i)).collect();
                    let index = choose::one_of(g, item.controller, item.object, labels)? as usize;
                    kinds.get(index)
                }
            }) else {
                return Ok(());
            };
            match chosen {
                0 => g.give_poison(player, 1),
                1 => g.change_energy(player, 1),
                2 => g.give_experience(player, 1),
                _ => g.give_rad(player, 1),
            }
        }
        _ => {}
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

pub static CARD: CardDef = CardDef {
    labels: &["Poison counter", "Energy counter", "Experience counter", "Rad counter"],
    abilities: &[
        triggered(
            when(EventMask::COUNTERS, plus_one_counters_put_on_a_permanent_you_control),
            may_pay_one_to_create_a_servo,
            "Whenever one or more +1/+1 counters are put on a permanent you control, you may pay {1}. If you do, create a 1/1 colorless Servo artifact creature token.",
        ),
        ability(
            cost("{3}").and(TAP),
            give_another_counter_of_a_chosen_kind,
            "{3}, {T}: Choose a counter on target permanent or player. Give that permanent or player another counter of that kind.",
        )
        .targets(&[target(permanent_or_player)]),
    ],
    ..oracle::ANIMATION_MODULE
};
