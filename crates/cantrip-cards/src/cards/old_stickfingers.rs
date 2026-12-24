use cantrip_api::*;
use cantrip_mechanics::{library, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Reveal cards from the top of your library until you reveal X creature cards. Put all creature cards revealed this way into your
/// graveyard, then put the rest on the bottom of your library in a random order" (CR 701.20a): X is the value announced for the
/// spell (CR 107.3a), which a spell countered before this resolves still had. With X of 0 nothing is revealed, and a library
/// holding fewer than X creature cards is revealed whole.
fn reveal_x_creature_cards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::spell_or_last_known(g, item.object).map_or(0, |spell| spell.x) as usize;
    let (found, rest) = library::reveal_until_n(g, item.controller, x, &|q, card| q.chars(card).is(CardType::Creature));
    g.put_into_graveyard(&found);
    library::rest_to_bottom_in_random_order(g, item.controller, &rest);
    Ok(())
}

/// "Old Stickfingers's power and toughness are each equal to the number of creature cards in your graveyard." (CR 604.3, 613.4a):
/// characteristic-defining, so it applies in every zone. In the graveyard it counts itself, since it is a creature card there; the
/// count reads the layers before this one, so it never asks for its own characteristics (CR 613.1).
fn power_and_toughness_are_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let count = statics::card_type_cards_in_your_graveyard(q, source, CardType::Creature) as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_creature_cards_in_your_graveyard,
        "Old Stickfingers's power and toughness are each equal to the number of creature cards in your graveyard.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        reveal_x_creature_cards,
        "When you cast this spell, reveal cards from the top of your library until you reveal X creature cards. Put all creature cards revealed this way into your graveyard, then put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::OLD_STICKFINGERS
};
