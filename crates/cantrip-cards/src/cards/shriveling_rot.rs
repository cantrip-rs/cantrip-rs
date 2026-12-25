use cantrip_api::*;
use cantrip_mechanics::{effects, entwine, triggers};
use cantrip_oracle as oracle;

/// Sets up the card's delayed ability number `ability` for the rest of this turn, controlled by this spell's controller (CR 603.7b).
fn watch_this_turn(g: &mut dyn Game, item: &StackItem, ability: u8) {
    let this = g.card_id(&CARD);
    g.delayed_trigger(DelayedWhen::ThisTurn, item.object, item.controller, AbilityRef::delayed(this, ability), Target::None);
}

/// Mode 1, "Until end of turn, whenever a creature is dealt damage, destroy it." (CR 611.2a, 603.7b): delayed ability 0.
fn destroy_creatures_dealt_damage_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    watch_this_turn(g, item, 0);
    Ok(())
}

/// Mode 2, "Until end of turn, whenever a creature dies, that creature's controller loses life equal to its toughness." (CR 611.2a,
/// 603.7b): delayed ability 1.
fn lose_life_when_creatures_die_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    watch_this_turn(g, item, 1);
    Ok(())
}

/// "Whenever a creature is dealt damage" (CR 120.2, 603.2c): any creature, whoever controls it and whatever dealt it the damage. The
/// creature is the trigger's subject.
fn creature_dealt_damage(q: &dyn Query, _: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(hurt) if q.chars(hurt).is(CardType::Creature))
}

/// "Whenever a creature dies" (CR 700.4, 603.10a): a creature as it last was on the battlefield, the trigger's subject, so the life its
/// controller loses is its toughness then (CR 608.2h).
fn creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let dead = triggers::dying(q, source, triggers::Which::A, event, |c, id| c.chars(id).is(CardType::Creature))?;
    Fired::about(Target::Object(dead))
}

/// "That creature's controller loses life equal to its toughness" (CR 119.3, 608.2h): the controller and the toughness the creature
/// last had on the battlefield.
fn lose_life_equal_to_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let controller = g.controller(creature);
    let toughness = i32::from(g.chars(creature).toughness.unwrap_or_default()).max(0);
    g.lose_life(controller, toughness);
    Ok(())
}

/// Entwine {2}{B} (CR 702.42a) on top of {2}{B}{B}. Neither mode targets.
static MODAL: ModalDef = entwine::modal(&[
    mode(destroy_creatures_dealt_damage_this_turn, "Until end of turn, whenever a creature is dealt damage, destroy it."),
    mode(
        lose_life_when_creatures_die_this_turn,
        "Until end of turn, whenever a creature dies, that creature's controller loses life equal to its toughness.",
    ),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{2}{B}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {2}{B} (choose both)"],
    delayed: &[
        triggered(when_dealt_damage(creature_dealt_damage), effects::destroy_subject, "Whenever a creature is dealt damage, destroy it."),
        triggered(
            when(EventMask::ZONE_CHANGE, creature_dies),
            lose_life_equal_to_its_toughness,
            "Whenever a creature dies, that creature's controller loses life equal to its toughness.",
        ),
    ],
    ..oracle::SHRIVELING_ROT
};
