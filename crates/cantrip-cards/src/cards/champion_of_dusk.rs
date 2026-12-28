use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "You draw X cards and you lose X life, where X is the number of Vampires you control." (CR 608.2h): X is counted once, as the
/// ability resolves (the ruling), before the cards are drawn; Vampire is a word of the text (CR 612.2) and any permanent with the
/// type counts.
fn draw_and_lose_per_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    let x = permanents_with_subtype_you_control(g, item.controller, vampire) as u32;
    effects::draw(g, item, x)?;
    g.lose_life(item.controller, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        draw_and_lose_per_vampire,
        "When this creature enters, you draw X cards and you lose X life, where X is the number of Vampires you control.",
    )],
    ..oracle::CHAMPION_OF_DUSK
};
