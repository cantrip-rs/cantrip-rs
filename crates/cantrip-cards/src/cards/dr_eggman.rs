use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, effects, hand, triggers, villainous};
use cantrip_oracle as oracle;

const DISCARD: u8 = 0;
const PUT: u8 = 1;

/// "Draw a card. Then each opponent faces a villainous choice — That player discards a card, or you may put a Construct, Robot, or
/// Vehicle card from your hand onto the battlefield." (CR 701.55a, 701.55d): each opponent in turn order, what one chose done before
/// the next chooses. The three words are read through the text (CR 612.2).
fn draw_then_the_choice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.end_sentence();
    let you = item.controller;
    let card = item.ability.card;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(you).any(|o| o == p)).collect();
    let options = [Label::Card(card, DISCARD), Label::Card(card, PUT)];
    villainous::each_faces_a_choice(g, item, &opponents, options, |g, opponent, chosen| {
        if chosen == DISCARD {
            discard_chosen(g, opponent, item.object, 1)?;
        } else {
            let words = g.words(item.object);
            let kinds = [words.subtype(Subtype::Construct), words.subtype(Subtype::Robot), words.subtype(Subtype::Vehicle)];
            hand::may_put_onto_battlefield(g, you, item.object, move |chars| kinds.into_iter().any(|kind| chars.has_subtype(kind)))?;
        }
        Ok(())
    })
}

/// Flying is a core keyword (CR 702.9).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        draw_then_the_choice,
        "At the beginning of your end step, draw a card. Then each opponent faces a villainous choice — That player discards a card, or you may put a Construct, Robot, or Vehicle card from your hand onto the battlefield.",
    )],
    labels: &["Discard a card", "Dr. Eggman's controller may put a Construct, Robot, or Vehicle card onto the battlefield"],
    ..oracle::DR_EGGMAN
};
