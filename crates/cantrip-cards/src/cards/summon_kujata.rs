use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, damage_each_target, effects, targets};
use cantrip_oracle as oracle;

/// I - "This creature deals 3 damage to each of up to two target creatures." (CR 120.3, 608.2b)
fn lightning(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 3);
    Ok(())
}

/// III - "Discard a card, then draw two cards. When you discard a card this way, ..." (CR 701.9a, 121.1, 603.12): an empty hand
/// discards nothing, still draws two and triggers nothing; the reflexive ability is about the card discarded.
fn fire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = choose_from_hand(g, you, item.object, 1)?;
    let discarded = g.discard_together(&chosen);
    g.end_sentence();
    effects::draw(g, item, 2)?;
    for card in discarded {
        g.reflexive_trigger(item.object, you, AbilityRef::delayed(item.ability.card, 0), Target::Object(card));
    }
    Ok(())
}

/// "This creature deals damage equal to that card's mana value to each opponent." (CR 202.3, 120.3, 608.2h): the Saga as it last
/// was, the card where the discard put it, X being 0 there (the ruling).
fn fire_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    let amount = g.mana_value(card);
    effects::damage_each_opponent(g, item, amount);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, lightning, "I \u{2014} Lightning \u{2014} This creature deals 3 damage to each of up to two target creatures.")
            .targets(&[targets::CREATURE.between(0, 2)]),
        chapter(2, effects::each_target_cant_block_this_turn, "II \u{2014} Ice \u{2014} Up to three target creatures can't block this turn.")
            .targets(&[targets::CREATURE.between(0, 3)]),
        chapter(3, fire, "III \u{2014} Fire \u{2014} Discard a card, then draw two cards. When you discard a card this way, this creature deals damage equal to that card's mana value to each opponent."),
    ],
    delayed: &[delayed_trigger(
        fire_damage,
        "When you discard a card this way, this creature deals damage equal to that card's mana value to each opponent.",
    )],
    ..oracle::SUMMON_KUJATA
};
