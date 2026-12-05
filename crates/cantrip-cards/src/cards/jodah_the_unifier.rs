use cantrip_api::*;
use cantrip_mechanics::statics::your_creatures;
use cantrip_mechanics::{cast_from_your_hand, choose, library, triggers};
use cantrip_oracle as oracle;

/// "Legendary creatures you control" (CR 205.4a): the creatures its controller controls that are legendary as the earlier
/// layers made them, so a copy effect (CR 613.1a) or a type-changing effect (CR 613.1d) that adds or removes the supertype counts.
fn your_legendary_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.supertypes.legendary && your_creatures(q, source, affected, so_far)
}

/// "... get +X/+X, where X is the number of legendary creatures you control" (CR 613.4c, layer 7c): every creature on the
/// battlefield under Jodah's controller that is legendary as the layers make it, each affected creature and Jodah among them,
/// and never an opponent's. Read again whenever the layers are.
fn plus_x_per_legendary_creature(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let x = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == you && q.chars(id).is(CardType::Creature) && q.chars(id).supertypes.legendary)
        .count() as i32;
    chars.power = chars.power.map(|power| power + x);
    chars.toughness = chars.toughness.map(|toughness| toughness + x);
}

/// "Whenever you cast a legendary spell from your hand" (CR 601.2a, 603.2, 205.4a, 109.5): a spell cast, not copied (CR 707.10), by
/// this ability's controller, legendary as it stands on the stack, from a hand that is theirs (`cast_from_your_hand`: a card in a
/// hand is its owner's, CR 400.3). The spell rides along as the trigger's subject.
fn you_cast_a_legendary_spell_from_your_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::legendary_spell_you_cast(q, me, event)?;
    let spell = fired.subject.object()?;
    cast_from_your_hand(q, spell, me.controller).then_some(fired)
}

/// "Exile cards from the top of your library until you exile a legendary nonland card with lesser mana value. You may cast that
/// card without paying its mana cost. Put the rest on the bottom of your library in a random order." (CR 701.13a, 608.2g, 118.9,
/// 401.4): the triggering spell's mana value is its mana cost's, X included, read as the ability resolves - as it last was on the
/// stack if it has left it (CR 202.3e, 608.2h, and the rulings). Each exiled card is judged as it is in exile, a double-faced card
/// by its front face (the rulings). The card may be cast at once or never, whichever face it may be cast as (a modal double-faced
/// card's nonland back face, legendary or not, and at any mana value: the rulings); not cast, it stays in exile, and only the other
/// exiled cards go to the bottom. A library that holds no such card is exiled whole and every card of it goes back, in a random order.
fn exile_until_a_lesser_legend_and_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let limit = g.mana_value(spell);
    let (exiled, found) = library::exile_until_nonland(g, you, None, &|q, card| q.chars(card).supertypes.legendary && q.mana_value(card) < limit);
    if let Some(card) = found {
        choose::cast_up_to_free(g, you, item.object, &[card], 1)?;
    }
    let rest: Vec<ObjectId> = exiled.into_iter().filter(|&card| Some(card) != found).collect();
    library::rest_of_exiled_to_bottom_in_random_order(g, &rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_legendary_creatures,
        plus_x_per_legendary_creature,
        "Legendary creatures you control get +X/+X, where X is the number of legendary creatures you control.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_legendary_spell_from_your_hand),
        exile_until_a_lesser_legend_and_cast_it,
        "Whenever you cast a legendary spell from your hand, exile cards from the top of your library until you exile a legendary nonland card with lesser mana value. You may cast that card without paying its mana cost. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::JODAH_THE_UNIFIER
};
