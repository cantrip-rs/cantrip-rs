use cantrip_api::*;
use cantrip_mechanics::{copy, first_draw_reveal, library, triggers};
use cantrip_oracle as oracle;

/// "Copy that card and you may cast the copy. That copy costs {2} less to cast" (CR 707.12, 608.2g, 601.2f): the copy is made in the
/// hand the card is in, as the card last existed there if it has left it (CR 608.2h, the rulings), and cast from it now or never.
fn copy_it_and_may_cast_the_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    let Some(copy) = g.create_copy(card, item.controller) else { return Ok(()) };
    copy::may_cast_this_copy(g, item.controller, copy, CastTerms { reduced: 2, ..CastTerms::default() })?;
    Ok(())
}

/// "You may reveal the first card you draw each turn as you draw it" is `PlayRule::MayRevealFirstDraw`: asked during the draw, with
/// nothing on the stack.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::MayRevealFirstDraw],
    abilities: &[
        triggered(
            first_draw_reveal::YOU_REVEAL_AN_INSTANT_OR_SORCERY_CARD_THIS_WAY,
            copy_it_and_may_cast_the_copy,
            "Whenever you reveal an instant or sorcery card this way, copy that card and you may cast the copy. That copy costs {2} less to cast.",
        ),
        triggered(
            triggers::THIS_DIES_OR_IS_EXILED,
            |g, item| library::may_put_what_this_became_into_library(g, item, LibraryPlace::FromTop(2)).map(drop),
            "When God-Eternal Kefnet dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.",
        ),
    ],
    ..oracle::GOD_ETERNAL_KEFNET
};
