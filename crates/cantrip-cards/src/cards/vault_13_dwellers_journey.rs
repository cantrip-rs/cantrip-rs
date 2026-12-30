use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, targets};
use cantrip_oracle as oracle;

/// "Up to one other target enchantment or creature that player controls" (CR 115.1, 109.1): not this Saga.
fn another_enchantment_or_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_or_enchantment(q, asker, t) && t != Target::Object(asker.source)
}

fn another_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    another_enchantment_or_creature(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

fn another_the_slots_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    another_enchantment_or_creature(q, asker, t) && matches!(t, Target::Object(id) if targets::controlled_by_slot_opponent(q, id))
}

/// "For each player" is the controller (a slot of their own) and each opponent (a slot each, in seat order).
const YOUR_OWN: TargetSpec = target(another_you_control).between(0, 1).labelled("Other enchantment or creature you control to exile");
const FOR_EACH_OPPONENT: TargetSpec = target(another_the_slots_opponent_controls)
    .between(0, TargetSpec::EACH_OPPONENT)
    .labelled("Enchantment or creature {player} controls to exile");

/// I: the targets still legal are exiled together until this Saga leaves the battlefield, and not at all if it already has (CR 610.3, 611.2b;
/// the ruling).
fn exile_for_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile_with(&targets::legal_objects(g, item), g.linked(item), true);
    Ok(())
}

/// III: "Return two cards exiled with this Saga to the battlefield under their owners' control and put the rest on the bottom of their
/// owners' libraries." (CR 607.2a, 608.2d, 401.4): this ability's controller chooses the two, or takes as many as there are; an owner of
/// several of the rest orders them (the ruling).
fn return_two_and_bottom_the_rest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    let rule = select::cards(select::as_many_as_can(2));
    let returned = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, exiled.clone(), rule)?;
    let rest: Vec<ObjectId> = exiled.into_iter().filter(|card| !returned.contains(card)).collect();
    let returning: Vec<(ObjectId, PlayerId)> = returned.iter().map(|&card| (card, g.obj(card).owner)).collect();
    g.put_all_onto_battlefield(&returning)?;
    g.end_sentence();
    library::put_on_owners_libraries(g, item.object, &rest, LibraryPlace::Bottom)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exile_for_each_player, "I \u{2014} For each player, exile up to one other target enchantment or creature that player controls until this Saga leaves the battlefield.")
            .targets(&[YOUR_OWN, FOR_EACH_OPPONENT]),
        chapter(2, effects::gain_life_and_scry::<2, 2>, "II \u{2014} You gain 2 life and scry 2."),
        chapter(3, return_two_and_bottom_the_rest, "III \u{2014} Return two cards exiled with this Saga to the battlefield under their owners' control and put the rest on the bottom of their owners' libraries."),
    ],
    ..oracle::VAULT_13_DWELLERS_JOURNEY
};
