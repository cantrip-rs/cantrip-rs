use cantrip_api::*;
use cantrip_mechanics::tokens::{self, VAMPIRE_LIFELINK};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// The X/X green Dinosaur creature token with trample (CR 111.4, 702.19): 0/0 as defined, its size given as it is made
/// (`Copiable::sized`).
pub static DINOSAUR_X_X_TRAMPLE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Trample]),
    text: "Trample",
    ..token!(Dinosaur)
};

/// "Other attacking creatures" (CR 506.3, 508.1k): every creature attacking as the ability resolves, whoever controls it, but
/// Ghalta and Mavren itself. A Dinosaur this ability makes is not one of them yet: X is read before it is created.
fn other_attacking_creatures(q: &dyn Query, me: ObjectId) -> Vec<ObjectId> {
    q.state().battlefield().iter().copied().filter(|&id| id != me && q.is_attacking(id) && q.chars(id).is(CardType::Creature)).collect()
}

/// "Create a tapped and attacking X/X green Dinosaur creature token with trample, where X is the greatest power among other
/// attacking creatures." (CR 111.4, 508.4, 107.1b): X is read as the ability resolves (the ruling), and with no other attacking
/// creature the token is 0/0 and dies to state-based actions (the ruling; CR 704.5f). X sets the token's power and toughness,
/// so a negative greatest power is kept, not raised to 0 (CR 107.1b's exception, 111.3; owner's ruling, #3716): the token is
/// -N/-N. It is X/X as it is made, its color and creature type the words of this card's text (CR 612.4), and its controller
/// chooses what it attacks as it enters - not necessarily what Ghalta and Mavren attacks; it was never declared as an
/// attacker (the rulings).
fn dinosaur(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = other_attacking_creatures(g, item.object).into_iter().filter_map(|id| g.chars(id).power).max().unwrap_or(0);
    let card = g.card_id(&DINOSAUR_X_X_TRAMPLE);
    let values = g.token_copy(card, item.object).unwrap_or(Copiable::of(card)).sized(x, x);
    g.create_token_copies_attacking(values, item.controller, 1, true, None)?;
    Ok(())
}

/// "Create X 1/1 white Vampire creature tokens with lifelink, where X is the number of other attacking creatures." (CR 111.1,
/// 101.4): counted as the ability resolves (the ruling), all made at once, and none with no other attacking creature.
fn vampires(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = other_attacking_creatures(g, item.object).len() as u32;
    tokens::create(g, item.controller, &VAMPIRE_LIFELINK, x)?;
    Ok(())
}

/// "Choose one" (CR 700.2b, 603.3c): the mode is chosen as the ability goes on the stack.
static MODAL: ModalDef = modes(&[
    mode(dinosaur, "Create a tapped and attacking X/X green Dinosaur creature token with trample, where X is the greatest power among other attacking creatures."),
    mode(vampires, "Create X 1/1 white Vampire creature tokens with lifelink, where X is the number of other attacking creatures."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOU_ATTACK,
        &MODAL,
        "Whenever you attack, choose one \u{2014}\n\u{2022} Create a tapped and attacking X/X green Dinosaur creature token with trample, where X is the greatest power among other attacking creatures.\n\u{2022} Create X 1/1 white Vampire creature tokens with lifelink, where X is the number of other attacking creatures.",
    )],
    ..oracle::GHALTA_AND_MAVREN
};

pub static EXTRA: &[&CardDef] = &[&DINOSAUR_X_X_TRAMPLE, &VAMPIRE_LIFELINK];
