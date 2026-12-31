use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers};
use cantrip_oracle as oracle;

/// "Surveil X, where X is the number of tapped Assassins you control" (CR 701.25, 608.2h): counted once, as this resolves.
/// Assassin is read through this card's words (CR 612).
fn surveil_the_tapped_assassins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let assassin = g.words(item.object).subtype(Subtype::Assassin);
    let tapped = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.obj(id).tapped && g.chars(id).has_subtype(assassin))
        .count();
    effects::surveil(g, item, tapped)
}

pub static CARD: CardDef = CardDef {
    block_rules: &[combat::power_three_or_greater_cant_block],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        surveil_the_tapped_assassins,
        "At the beginning of your end step, surveil X, where X is the number of tapped Assassins you control.",
    )],
    ..oracle::LYDIA_FRYE
};
