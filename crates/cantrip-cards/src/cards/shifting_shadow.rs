use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::{has_delayed_ability, have_haste};
use cantrip_mechanics::{library, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Destroy this creature. Reveal cards from the top of your library until you reveal a creature card. Put that card onto the
/// battlefield and attach Shifting Shadow to it, then put all other cards revealed this way on the bottom of your library in a random
/// order." (CR 701.8a, 701.20a, 701.3a): "you" is the creature's controller (CR 113.8), and Shifting Shadow is the Aura that gave the
/// creature this ability (CR 201.5a, `Acquired::source`), attached to nothing more once it has left the battlefield. The rest happens
/// though the creature is not destroyed, and with no creature card revealed, or one Shifting Shadow can't enchant, it becomes
/// attached to nothing even so (the rulings of 2017-08-25).
fn trade_this_creature_for_the_next(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let shadow = item.instance.acquired.source;
    g.destroy(item.object);
    g.end_sentence();
    let (found, rest) = library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Creature));
    let creature = match found {
        Some(card) => Some(g.put_onto_battlefield(card, you, false)?).filter(|&id| g.is_on_battlefield(id)),
        None => None,
    };
    if g.is_on_battlefield(shadow) && !creature.is_some_and(|creature| g.attach(shadow, creature)) {
        g.unattach(shadow);
    }
    if found.is_some() {
        g.end_sentence();
    }
    library::rest_to_bottom_in_random_order(g, you, &rest);
    Ok(())
}

/// "Enchanted creature has haste and '...'" (CR 613.1f): one effect in layer 6.
fn has_haste_and_the_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_haste(view, source, chars);
    has_delayed_ability::<0>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(
        YOUR_UPKEEP,
        trade_this_creature_for_the_next,
        "At the beginning of your upkeep, destroy this creature. Reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and attach Shifting Shadow to it, then put all other cards revealed this way on the bottom of your library in a random order.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attached_object,
        has_haste_and_the_ability,
        "Enchanted creature has haste and \"At the beginning of your upkeep, destroy this creature. Reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and attach Shifting Shadow to it, then put all other cards revealed this way on the bottom of your library in a random order.\"",
    )],
    ..oracle::SHIFTING_SHADOW
};
