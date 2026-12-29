use cantrip_api::*;
use cantrip_mechanics::{attach, choose, select, targets, triggers};
use cantrip_oracle as oracle;

/// "You may put a creature card you own with lesser mana value from your hand or from the command zone onto the battlefield.
/// If you do, return this card to the battlefield attached to that creature at the beginning of the next end step." (CR
/// 603.6c, 603.7, 608.2h): lesser than the mana value the dead creature last had; the cards of the command zone are offered
/// only if "you" own them. This Aura's card is the one the Aura became as it went to the graveyard (CR 400.7f): one that has
/// left it since stays where it is. "That creature" is the one put onto the battlefield.
fn put_a_lesser_creature_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(dead) = item.subject.object() else { return Ok(()) };
    let you = item.controller;
    let limit = g.mana_value(dead);
    let mut cards = g.state().zone(Zone::hand(you)).to_vec();
    cards.extend(g.state().zone(Zone::COMMAND).iter().copied().filter(|&id| g.obj(id).owner == you));
    cards.retain(|&id| g.chars(id).is(CardType::Creature) && g.mana_value(id) < limit);
    let rule = select::cards(select::up_to(1)).called("creature");
    let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, rule)?.first() else {
        return Ok(());
    };
    let aura = g.found_aura_after_enchanted_left(item.object, dead).first().map_or(Target::None, |&card| Target::Object(card));
    let creature = g.put_onto_battlefield(card, you, false)?;
    g.end_sentence();
    let entered: Vec<ObjectId> = Some(creature).filter(|&id| g.is_on_battlefield(id)).into_iter().collect();
    g.delayed_trigger_with(
        DelayedWhen::Step { step: Step::End, on_turn_of: None },
        item.object,
        you,
        AbilityRef::delayed(item.ability.card, 0),
        aura,
        &entered,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_DIES_ABOUT_IT,
        put_a_lesser_creature_then_return,
        "When enchanted creature dies, you may put a creature card you own with lesser mana value from your hand or from the command zone onto the battlefield. If you do, return this card to the battlefield attached to that creature at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(attach::return_this_card_attached_to_those_creatures, "Return this card to the battlefield attached to that creature.")],
    ..oracle::NEXT_OF_KIN
};
