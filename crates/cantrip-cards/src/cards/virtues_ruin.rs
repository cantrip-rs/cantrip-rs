use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Destroy all white creatures." (CR 701.8a): whoever controls them, at once, the color read through the words of the spell's text.
fn destroy_all_white_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed = effects::creatures_on_the_battlefield_of_color(g, item.object, Color::White);
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], destroy_all_white_creatures), ..oracle::VIRTUES_RUIN };
