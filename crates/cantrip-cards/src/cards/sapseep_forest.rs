use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Activate only if you control two or more green permanents." (CR 602.5b, 105.2): permanents of the color green, read
/// through the layers and the words of this land's text (CR 612.2).
fn two_green_permanents(q: &dyn Query, asker: &Asker) -> bool {
    let green = q.words(asker.source).color(Color::Green);
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).colors.has(green)).count() >= 2
}

pub static CARD: CardDef = CardDef {
    // "This land enters tapped." (CR 614.1d): the shared tapped entry. "{T}: Add {G}" is the Forest type's own (CR 305.6).
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{G}, {T}"),
        effects::gain_life_amount::<1>,
        "{G}, {T}: You gain 1 life. Activate only if you control two or more green permanents.",
    )
    .condition(two_green_permanents)],
    ..oracle::SAPSEEP_FOREST
};
