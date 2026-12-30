use cantrip_api::*;
use cantrip_mechanics::{effects, target_creature_becomes_chosen_colors, targets};
use cantrip_oracle as oracle;

/// "Target creature becomes the color or colors of your choice until end of turn. Draw a card." (CR 121.1): the two sentences are
/// two instructions, and the card is drawn only if the spell still resolves (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_becomes_chosen_colors(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    labels: &["White", "Blue", "Black", "Red", "Green"],
    ..oracle::QUICKCHANGE
};
