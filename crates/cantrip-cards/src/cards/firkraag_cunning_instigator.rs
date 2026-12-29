use cantrip_api::*;
use cantrip_mechanics::{goad, history, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more Dragons you control attack an opponent": the opponent, "that player", is the trigger's subject.
fn dragons_you_control_attack_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::one_or_more_of_subtype_you_control_attack_a_player::<{ lands::sub(Subtype::Dragon) }>(q, me, event)?;
    Some(Fired { subject: Target::Player(PlayerId(fired.data[1] as u8)), ..fired })
}

/// "If that creature had to attack this combat" (CR 506.7 and the 2022-06-10 ruling): a requirement to attack applied to it as it
/// was declared as an attacker. A creature put onto the battlefield attacking was never declared (CR 508.4).
fn had_to_attack_this_combat(q: &dyn Query, creature: ObjectId) -> bool {
    history::this_combat(q).iter().any(|r| matches!(r.event, Event::Attacks { attacker, required: true, .. } if attacker == creature))
}

/// "Whenever a creature deals combat damage to one of your opponents, if that creature had to attack this combat" (CR 603.4): what
/// was so as it was declared stays so, so the condition is as true when the ability resolves as when it triggers.
fn creature_that_had_to_attack_damages_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_deals_combat_damage_to_one_of_your_opponents(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|creature| had_to_attack_this_combat(q, creature)))
}

/// "You put a +1/+1 counter on Firkraag and you draw a card", the card drawn though Firkraag has left.
fn grow_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, dragons_you_control_attack_an_opponent),
            goad::goad_first_target,
            "Whenever one or more Dragons you control attack an opponent, goad target creature that player controls.",
        )
        .targets(&[target(targets::creature_that_player_controls)])
        .once_per_batch()
        .batch_by_data(),
        triggered(
            when_asked(EventMask::DAMAGE, creature_that_had_to_attack_damages_an_opponent),
            grow_and_draw,
            "Whenever a creature deals combat damage to one of your opponents, if that creature had to attack this combat, you put a +1/+1 counter on Firkraag and you draw a card.",
        ),
    ],
    ..oracle::FIRKRAAG_CUNNING_INSTIGATOR
};
