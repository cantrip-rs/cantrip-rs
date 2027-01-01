use cantrip_api::*;
use cantrip_mechanics::{choose, effects, foretell, library, statics, triggers};
use cantrip_oracle as oracle;

/// "Gets +1/+1 for each card in your hand and each foretold card you own in exile" (CR 613.4c, 702.143c-d): "your" is the
/// permanent's controller, and this functions only on the battlefield (the ruling).
fn plus_hand_and_foretold_cards(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let n = (q.state().hand_cards(you).count() + foretell::foretold_cards_in_exile(q.state(), you)) as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

/// "Choose a card type, then reveal the top two cards of your library. Put all cards of the chosen type revealed this way into your
/// hand and the rest on the bottom of your library in any order." (CR 205.2a, 701.20a, 401.4): any card type, never a supertype
/// or subtype (the ruling), and a card with several types is of each of them.
fn choose_a_type_and_reveal_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = g.card_id(&CARD);
    let labels = (0..CardType::WORDS.len() as u8).map(|i| Label::Card(card, i)).collect();
    let chosen = choose::one_of(g, item.controller, item.object, labels)?;
    g.end_sentence();
    let kind = CardType::named(CardType::WORDS[chosen as usize]);
    library::reveal_top_all_to_hand_rest_to_bottom_in_any_order(g, item, 2, &|chars| kind.is_some_and(|kind| chars.is(kind)))
}

/// "Return it to its owner's hand, then scry 2." (CR 400.3, 701.22a): the scry is done though it has left.
fn return_then_scry(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_this_to_hand(g, item)?;
    g.end_sentence();
    effects::scry_two(g, item)
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        return_then_scry,
        "Whenever Hakka deals combat damage to a player, return it to its owner's hand, then scry 2.",
    )],
    ..oracle::HAKKA_WHISPERING_RAVEN
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_hand_and_foretold_cards,
        "Alrund gets +1/+1 for each card in your hand and each foretold card you own in exile.",
    )],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        choose_a_type_and_reveal_two,
        "At the beginning of your end step, choose a card type, then reveal the top two cards of your library. Put all cards of the chosen type revealed this way into your hand and the rest on the bottom of your library in any order.",
    )],
    labels: CardType::WORDS,
    back: Some(&BACK),
    ..oracle::ALRUND_GOD_OF_THE_COSMOS
};
