use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// Any number may be chosen (CR 107.1b), as far as twice as many cards can be counted (RX-8, beyond practical scale). With 0 chosen
/// no coin is flipped and no card is drawn.
const MOST: u32 = u32::MAX / 2;

fn flip_the_chosen_number(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let flips = choose::number(g, item.controller, item.object, 0, MOST, "Choose how many coins to flip")?;
    for _ in 0..flips {
        if !g.flip_coin(item.controller) {
            return Ok(());
        }
    }
    g.end_sentence();
    g.draw(item.controller, 2 * flips);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], flip_the_chosen_number), ..oracle::SQUEES_REVENGE };
