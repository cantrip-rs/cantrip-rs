use cantrip_api::*;
use cantrip_mechanics::{entwine, tokens};
use cantrip_oracle as oracle;

/// The X/X black Demon creature token with flying that Promise of Power makes, sized by it.
static DEMON: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Demon)
};

/// "You draw five cards and you lose 5 life" (CR 121.1, 119.3): the controller draws, then loses the life.
fn draw_five_and_lose_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 5);
    g.lose_life(item.controller, 5);
    Ok(())
}

/// "Create an X/X black Demon creature token with flying, where X is the number of cards in your hand" (CR 111.1, 608.2h). X is
/// counted as the spell resolves, so entwined (the draw is the first mode, CR 702.42b) it counts the cards drawn.
fn create_demon_sized_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = cantrip_mechanics::cards_in_hand(g, item.controller).min(i32::MAX as usize) as i32;
    tokens::create_sized(g, item.object, item.controller, &DEMON, (x, x), 1)?;
    Ok(())
}

/// Each mode is chosen on its own (CR 700.2). Entwined, the draw comes first, then the Demon (CR 702.42b).
static MODAL: ModalDef = entwine::modal(&[
    mode(draw_five_and_lose_five, "You draw five cards and you lose 5 life."),
    mode(create_demon_sized_to_hand, "Create an X/X black Demon creature token with flying, where X is the number of cards in your hand."),
]);

/// "Entwine {4}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{4}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {4} (choose both)"],
    ..oracle::PROMISE_OF_POWER
};

pub static EXTRA: &[&CardDef] = &[&DEMON];
