use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Return all nonblue creatures to their owners' hands." (CR 101.4, 105.2, 400.3): every creature that has no blue among its
/// colors, whoever controls it, at once; a creature that is blue and another color is not nonblue (the ruling). "Blue" is read
/// through this spell's words (CR 612.2).
fn return_nonblue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blue = g.words(item.object).color(Color::Blue);
    let creatures: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).colors.has(blue)).collect();
    g.return_to_hand(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], return_nonblue), ..oracle::INUNDATE };
