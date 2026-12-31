use cantrip_api::*;
use cantrip_oracle as oracle;

/// Neither answer is the default: a hand is not given up by passing through its questions.
const EXILE_YOUR_HAND: Question = Question::new(
    "ExileHandAndRedraw",
    "Use {source}: exile all the cards from your hand, then draw that many?",
    "They stay exiled for the rest of the game. This is no mulligan: next you keep the hand you have then, or mulligan",
    "Exile and draw",
    "Don't use it",
)
.no_default();

/// "Exile all the cards from your hand, then draw that many cards": this card is one of them.
fn exile_your_hand(g: &mut dyn Game, _: ObjectId, you: PlayerId) {
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let exiled = g.exile_all(&hand).len();
    g.draw(you, exiled as u32);
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}.")],
    // "Any time you could mulligan and this card is in your hand, you may ..." (CR 103.5b).
    mulligan_time: Some(MulliganTimeAction { ask: &EXILE_YOUR_HAND, act: exile_your_hand }),
    ..oracle::SERUM_POWDER
};
