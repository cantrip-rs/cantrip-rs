use cantrip_api::*;
use cantrip_mechanics::{choose, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever one or more +1/+1 counters are put on a permanent you control" (CR 122.6, 603.2c): put by anyone, onto a permanent
/// on the battlefield that this module's controller controls, once however many were put at once, by however many players (`sums_per_subject`).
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

/// "{3}, {T}: Choose a counter on target permanent or player. Give that permanent or player another counter of that kind." (CR 122.1,
/// 608.2d): a permanent's kind is chosen among the counters it has; a player's among the kinds of
/// player counter it has, each then given one more of the same kind. A target with no counters gets nothing.
fn give_another_counter_of_a_chosen_kind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.state().target(item, 0) {
        Target::Object(object) => {
            if let Some(kind) = g.choose_counter_kind(item.controller, item.object, object)? {
                g.add_counters_by(item.controller, object, kind, 1);
            }
        }
        Target::Player(player) => {
            let has = g.state().player(player);
            let kinds: Vec<PlayerCounter> = PlayerCounter::ALL.into_iter().filter(|kind| kind.on(has) > 0).collect();
            let Some(&chosen) = (match kinds.len() {
                0 => None,
                1 => kinds.first(),
                _ => {
                    let card = g.card_id(&CARD);
                    // The card's labels are in the order of the kinds.
                    let labels = kinds.iter().map(|&kind| Label::Card(card, kind as u8)).collect();
                    let index = choose::one_of(g, item.controller, item.object, labels)? as usize;
                    kinds.get(index)
                }
            }) else {
                return Ok(());
            };
            match chosen {
                PlayerCounter::Poison => g.give_poison(player, 1),
                PlayerCounter::Energy => g.change_energy(player, 1),
                PlayerCounter::Experience => g.give_experience(player, 1),
                PlayerCounter::Rad => g.give_rad(player, 1),
                PlayerCounter::Contract => g.give_contract(player, 1),
            }
        }
        _ => {}
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::SERVO];

pub static CARD: CardDef = CardDef {
    labels: &["Poison counter", "Energy counter", "Experience counter", "Rad counter", "Contract counter"],
    abilities: &[
        triggered(
            when(EventMask::COUNTERS, plus_one_counters_put_on_a_permanent_you_control),
            may_pay_one_to_create_a_servo,
            "Whenever one or more +1/+1 counters are put on a permanent you control, you may pay {1}. If you do, create a 1/1 colorless Servo artifact creature token.",
        )
        .sums_per_subject(),
        ability(
            cost("{3}").and(TAP),
            give_another_counter_of_a_chosen_kind,
            "{3}, {T}: Choose a counter on target permanent or player. Give that permanent or player another counter of that kind.",
        )
        .targets(&[target(permanent_or_player)]),
    ],
    ..oracle::ANIMATION_MODULE
};
