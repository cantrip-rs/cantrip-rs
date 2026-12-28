use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Draw two cards." (CR 121.1)
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

/// "Discard your hand." (CR 701.9a): the whole hand at once, with no choice.
fn discard_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.discard_hand(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "You may play an additional land on each of your turns." (CR 305.2: cumulative with other such effects, the ruling.)
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    abilities: &[
        triggered(triggers::YOU_CAST_A_SPELL, draw_two, "Whenever you cast a spell, draw two cards."),
        triggered(triggers::YOUR_END_STEP, discard_your_hand, "At the beginning of your end step, discard your hand."),
    ],
    ..oracle::SONG_OF_CREATION
};
