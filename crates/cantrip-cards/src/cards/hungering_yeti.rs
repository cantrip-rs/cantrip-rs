use cantrip_api::*;
use cantrip_oracle as oracle;

/// "As long as you control a green or blue permanent, you may cast this spell as though it had flash" (CR 601.3b): this spell's
/// own flash condition, true while its controller controls a permanent that is green or blue (CR 105.2).
fn you_control_a_green_or_blue_permanent(q: &dyn Query, asker: &Asker) -> bool {
    let words = q.words(asker.source);
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let colors = q.chars(id).colors;
        colors.has(words.color(Color::Green)) || colors.has(words.color(Color::Blue))
    })
}

pub static CARD: CardDef = CardDef {
    flash_if: Some(you_control_a_green_or_blue_permanent),
    ..oracle::HUNGERING_YETI
};
