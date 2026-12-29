use cantrip_api::*;
use cantrip_mechanics::{choose, devoid};
use cantrip_oracle as oracle;

/// "As this creature enters, it becomes your choice of a 3/3 creature with flying, a 2/5 creature with vigilance, or a 0/12 creature
/// with defender" (CR 614.1c, 707.2): it sets its own copiable values, on whatever it is so far, and copies nothing.
fn becomes_your_choice(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..3)?;
    let ((power, toughness), keyword) = match entering.chosen_option.map(|chosen| chosen.index) {
        Some(0) => ((3, 3), Keyword::Flying),
        Some(1) => ((2, 5), Keyword::Vigilance),
        _ => ((0, 12), Keyword::Defender),
    };
    let so_far = entering.copy.unwrap_or_else(|| g.copiable_values(entering.object));
    entering.copy = Some(so_far.sized(power, toughness).with_keyword(keyword));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    enters_as_copy: Some(becomes_your_choice),
    labels: &["3/3 creature with flying", "2/5 creature with vigilance", "0/12 creature with defender"],
    ..oracle::CORRUPTED_SHAPESHIFTER
};
