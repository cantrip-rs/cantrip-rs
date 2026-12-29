use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gains flying until end of turn. If you control a white permanent, return View from Above to its owner's
/// hand." (CR 608.2c, 608.2h, 608.2n): the colors of your permanents are read as it resolves; the spell then goes from the
/// stack to the hand and never to the graveyard (the ruling). The color word is read through the spell's text (CR 612.2).
fn fly_and_maybe_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>(g, item)?;
    g.end_sentence();
    let white = g.words(item.object).color(Color::White);
    if g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).colors.has(white)) {
        g.return_to_hand(&[item.object]);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], fly_and_maybe_return), ..oracle::VIEW_FROM_ABOVE };
