use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Put target card from your graveyard on the bottom of your library." (CR 401.4).
fn put_on_the_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = targets::object(g, item, 0) {
        g.put_into_library(&[card], LibraryPlace::Bottom);
    }
    Ok(())
}

/// "Activate only if you control two or more white permanents." (CR 602.5b): the color read through this land's words (CR 612.2),
/// asked only as it is activated (the ruling of 2018-12-07).
fn you_control_two_white_permanents(q: &dyn Query, asker: &Asker) -> bool {
    let white = q.words(asker.source).color(Color::White);
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).colors.has(white)).count() >= 2
}

/// Its "{T}: Add {W}." is the Plains type's own (CR 305.6).
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{W}, {T}"),
        put_on_the_bottom,
        "{W}, {T}: Put target card from your graveyard on the bottom of your library. Activate only if you control two or more white permanents.",
    )
    .targets(&[targets::CARD_IN_YOUR_GRAVEYARD])
    .condition(you_control_two_white_permanents)],
    ..oracle::MISTVEIL_PLAINS
};
