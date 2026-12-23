use cantrip_api::*;
use cantrip_mechanics::hideaway;
use cantrip_mechanics::hideaway_play::play_exiled_card;
use cantrip_mechanics::tokens::{self, CITIZEN};
use cantrip_mechanics::triggers::{CREATURE_YOU_CONTROL_ATTACKS, THIS_ENTERS};
use cantrip_oracle as oracle;

fn hide_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hideaway(g, item, 5)
}

/// "Whenever you attack with one or more creatures, create that many 1/1 green and white Citizen creature tokens. Then if you
/// control ten or more creatures, you may play the exiled card without paying its mana cost" (CR 508.1, 111.1, 118.9, 608.2c).
/// "That many" is the creatures of the declaration that triggered it, one that has left the battlefield since among them
/// (`Query::event_objects`), not those of another combat this turn. The new tokens count toward the ten.
fn make_citizens_then_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let attackers = g.event_objects(item).len() as u32;
    tokens::create(g, you, &CITIZEN, attackers)?;
    let creatures = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .count();
    if creatures >= 10 {
        play_exiled_card(g, item, you)?;
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&CITIZEN];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, hide_a_card, "Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)"),
        triggered(CREATURE_YOU_CONTROL_ATTACKS, make_citizens_then_play, "Whenever you attack with one or more creatures, create that many 1/1 green and white Citizen creature tokens. Then if you control ten or more creatures, you may play the exiled card without paying its mana cost.").once_per_batch(),
    ],
    ..oracle::RABBLE_ROUSING
};
