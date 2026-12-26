use cantrip_api::*;
use cantrip_mechanics::{choose, exchange, select, tokens};
use cantrip_oracle as oracle;

const DOG_TEXT: &str = "This token's power and toughness are each equal to twice the number of cards in your hand.";

fn twice_the_cards_in_your_hand(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let twice = 2 * q.state().zone(Zone::hand(q.controller(source))).len() as i32;
    chars.power = Some(twice);
    chars.toughness = Some(twice);
}

/// The blue Dog Illusion creature token.
pub static DOG_ILLUSION: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    statics: &[characteristic_defining(Layer::PtDefine, twice_the_cards_in_your_hand, DOG_TEXT).lost_pt(0, 0)],
    text: DOG_TEXT,
    ..token!(Dog Illusion)
};

pub static EMBLEM: CardDef = CardDef {
    name: "Mordenkainen emblem",
    has_cost: false,
    play_rules: &[PlayRule::MaximumHandSize(None)],
    text: "You have no maximum hand size.",
    ..CardDef::BLANK
};

/// +2: "Draw two cards, then put a card from your hand on the bottom of your library."
fn draw_two_then_bottom_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 2);
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::PutOnBottom, hand, select::cards(select::as_many_as_can(1)))?;
    g.put_into_library(&chosen, LibraryPlace::Bottom);
    Ok(())
}

fn create_dog(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &DOG_ILLUSION, 1)?;
    Ok(())
}

/// -10: "Exchange your hand and library, then shuffle. You get an emblem ...": the cards of the two zones trade places
/// (CR 701.12d), none of them drawn (the ruling).
fn exchange_hand_and_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    exchange::zones(g, you, ZoneKind::Hand, ZoneKind::Library);
    g.end_sentence();
    g.shuffle(you);
    g.end_sentence();
    tokens::create_emblem(g, you, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), draw_two_then_bottom_one, "+2: Draw two cards, then put a card from your hand on the bottom of your library."),
        ability(loyalty(-2), create_dog, "\u{2212}2: Create a blue Dog Illusion creature token with \"This token's power and toughness are each equal to twice the number of cards in your hand.\""),
        ability(loyalty(-10), exchange_hand_and_library, "\u{2212}10: Exchange your hand and library, then shuffle. You get an emblem with \"You have no maximum hand size.\""),
    ],
    ..oracle::MORDENKAINEN
};

pub static EXTRA: &[&CardDef] = &[&DOG_ILLUSION, &EMBLEM];
