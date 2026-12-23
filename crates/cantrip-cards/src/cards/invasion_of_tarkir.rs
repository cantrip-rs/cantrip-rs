use cantrip_api::*;
use cantrip_mechanics::{choose, lands, select, targets, triggers};
use cantrip_oracle as oracle;

const DRAGON_CARDS: Selection = Selection::of(select::ANY_NUMBER, &[select::subtype_card(Subtype::Dragon)]).called("Dragon");

/// "Reveal any number of Dragon cards from your hand. When you do, ..." (CR 701.20a, 603.12): the reflexive ability triggers
/// with the number revealed, and none is a number too (its ruling: 2 damage).
fn reveal_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let revealed = choose::select(g, you, item.object, Purpose::Reveal, hand, DRAGON_CARDS)?;
    g.reveal(you, &revealed);
    g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(g.card_id(&CARD), 0), Target::None, revealed.len() as u32);
    Ok(())
}

/// "This Siege deals X plus 2 damage to any other target, where X is the number of cards revealed this way." (CR 120.3)
fn x_plus_two_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0) {
        g.damage(item.object, item.target(0), item.x + 2);
    }
    Ok(())
}

/// "It deals 2 damage to any target" (CR 120.3): the attacking Dragon is the source, as it last was if it has left (CR 608.2h).
fn that_dragon_deals_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(dragon) = item.subject
        && g.target_legal(item, 0)
    {
        g.damage(dragon, item.target(0), 2);
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        that_dragon_deals_two,
        "Whenever a Dragon you control attacks, it deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::DEFIANT_THUNDERMAW
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        reveal_dragons,
        "When this Siege enters, reveal any number of Dragon cards from your hand. When you do, this Siege deals X plus 2 damage to any other target, where X is the number of cards revealed this way.",
    )],
    delayed: &[delayed_trigger(x_plus_two_damage, "When you do, this Siege deals X plus 2 damage to any other target, where X is the number of cards revealed this way.")
        .targets(&[targets::ANY_OTHER_TARGET])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_TARKIR
};
