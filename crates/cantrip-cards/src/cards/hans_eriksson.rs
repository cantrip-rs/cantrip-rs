use cantrip_api::*;
use cantrip_mechanics::{combat, top_of_library, triggers::THIS_ATTACKS_DEFENDER};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it's a creature card, put it onto the battlefield tapped and attacking defending player or a
/// planeswalker they control. Otherwise, put that card into your hand." (CR 508.4, 508.5): the defending player is the one Hans attacked,
/// or who controlled the planeswalker it attacked; you choose among that player and their planeswalkers, not a battle. With none of
/// them left to attack the creature is only tapped. An empty library reveals nothing.
fn reveal_the_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    if !g.chars(top).is(CardType::Creature) {
        g.reveal(you, &[top]);
        g.return_to_hand_revealed(&[top]);
        return Ok(());
    }
    g.begin_effect_reveal(you, &[top]);
    let defending = g.defending_player(item.object);
    let mut attackable = g.enter_attacking_targets(you);
    attackable.retain(|&t| match t {
        Target::Object(id) => g.chars(id).is(CardType::Planeswalker) && Some(g.controller(id)) == defending,
        _ => t.player() == defending,
    });
    let creature = match combat::choose_among(g, you, item.object, &attackable)? {
        Some(defender) => g.put_onto_battlefield_attacking(top, you, defender, &[])?,
        None => g.put_onto_battlefield(top, you, true)?,
    };
    g.end_effect_reveal(&[top]);
    // "When you put a creature card onto the battlefield this way" (CR 603.12): not when something kept it from entering.
    if g.is_on_battlefield(creature) {
        g.reflexive_trigger(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::Object(creature));
    }
    Ok(())
}

/// "It fights Hans Eriksson" (CR 701.14b): no fight unless both are still creatures on the battlefield.
fn it_fights_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.fight(creature, item.object);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS_DEFENDER,
        reveal_the_top_card,
        "Whenever Hans Eriksson attacks, reveal the top card of your library. If it's a creature card, put it onto the battlefield tapped and attacking defending player or a planeswalker they control. Otherwise, put that card into your hand. When you put a creature card onto the battlefield this way, it fights Hans Eriksson.",
    )],
    delayed: &[delayed_trigger(it_fights_this, "When you put a creature card onto the battlefield this way, it fights Hans Eriksson.")],
    ..oracle::HANS_ERIKSSON
};
