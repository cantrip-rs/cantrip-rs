use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{choose, pump, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Black cards" (CR 105.2): the color word read through the words of the text that asks (CR 612.2).
fn black(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let black = q.words(choice.source).color(Color::Black);
    Verdict::each(choice, |card| q.chars(card).colors.has(black))
}

/// "X black cards": any number of them, none included (CR 107.3).
const BLACK_CARDS: Selection = Selection::of(select::ANY_NUMBER, &[select::part(&(black as SelectFn), 0, "")]).called("black");

/// "You may reveal X black cards in your hand. If you do, target creature gets -X/-X until end of turn." (CR 701.20a, 608.2c-d,
/// 611.2a): the target is chosen as the ability goes on the stack; how many cards to reveal, and which, as it resolves, with no
/// time to respond in between (the rulings, 2021-03-19). A target no longer legal, and nothing is revealed (CR 608.2b).
fn reveal_black_cards_to_shrink_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    // Asked of any hand with a card: asking only of one with a black card would tell the others it is there (CR 400.2).
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let revealed = choose::select(g, you, item.object, Purpose::Reveal, hand, BLACK_CARDS)?;
    g.reveal(you, &revealed);
    g.end_sentence();
    let x = revealed.len() as i32;
    pump(g, item.object, creature, -x, -x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        reveal_black_cards_to_shrink_target,
        "When this creature enters, you may reveal X black cards in your hand. If you do, target creature gets -X/-X until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    madness: Some(mana("{1}{B}")),
    ..oracle::NIGHTSHADE_ASSASSIN
};
