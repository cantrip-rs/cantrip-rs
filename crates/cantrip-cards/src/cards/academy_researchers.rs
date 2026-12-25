use cantrip_api::*;
use cantrip_mechanics::{choose, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may put an Aura card from your hand onto the battlefield attached to this creature" (CR 303.4f, 608.2d): only an Aura card
/// that could legally enchant this creature may be chosen (the ruling, 2007-07-15), and none could once it has left the battlefield.
/// Asked whenever the hand has a card (CR 400.2). Aura is a word of this ability's text (CR 612.2).
fn put_aura_attached_to_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let mut eligible = Vec::new();
    for &card in &hand {
        if g.chars(card).has_subtype(aura) && g.could_enter_attached(card, you, item.object) {
            eligible.push(card);
        }
    }
    let chosen = choose::cards_from(g, you, item.object, Purpose::PutOntoBattlefield, hand, eligible, 1, true)?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield_attached(card, you, item.object)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        put_aura_attached_to_this,
        "When this creature enters, you may put an Aura card from your hand onto the battlefield attached to this creature.",
    )],
    ..oracle::ACADEMY_RESEARCHERS
};
