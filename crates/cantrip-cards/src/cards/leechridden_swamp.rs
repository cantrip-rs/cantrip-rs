use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Activate only if you control two or more black permanents." (CR 602.5b, 105.2): permanents of the color black, read
/// through the layers and the words of this land's text (CR 612.2).
fn two_black_permanents(q: &dyn Query, asker: &Asker) -> bool {
    let black = q.words(asker.source).color(Color::Black);
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).colors.has(black)).count() >= 2
}

pub static CARD: CardDef = CardDef {
    // "{T}: Add {B}" is the Swamp type's own (CR 305.6).
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{B}, {T}"),
        effects::each_opponent_loses_1_life,
        "{B}, {T}: Each opponent loses 1 life. Activate only if you control two or more black permanents.",
    )
    .condition(two_black_permanents)],
    ..oracle::LEECHRIDDEN_SWAMP
};
