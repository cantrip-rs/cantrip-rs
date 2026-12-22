use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "It becomes night. Discard any number of cards, then draw that many cards plus one." (CR 732.1, 701.9, 121.1): the game gains the
/// night designation first (CR 732.1), and then the discard and the draw resolve as the second instruction.
fn into_the_night(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.become_night()?;
    g.end_sentence();
    effects::discard_any_number_then_draw_that_many_plus_one(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], into_the_night), ..oracle::INTO_THE_NIGHT };
