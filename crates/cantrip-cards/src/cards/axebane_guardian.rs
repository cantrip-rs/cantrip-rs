use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Add X mana in any combination of colors, where X is the number of creatures you control with defender" (CR 106.1a,
/// 605.3b): X is counted as the mana ability resolves (the ruling), each permanent read through the layers - a creature
/// that has defender, Axebane Guardian itself included, and not a permanent with defender that is no longer a creature
/// (CR 613.1d, 613.1f); with none, no mana is added and nothing is asked.
fn add_defenders_in_any_combination(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let x = g
        .permanents_of(asker.controller)
        .into_iter()
        .map(|id| g.chars(id))
        .filter(|c| c.is(CardType::Creature) && c.keywords.has(Keyword::Defender))
        .count() as u32;
    mana::add_in_any_combination(g, asker, ColorSet(0b11111), x)
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        cost("{T}"),
        add_by(add_defenders_in_any_combination),
        "{T}: Add X mana in any combination of colors, where X is the number of creatures you control with defender.",
    )],
    ..oracle::AXEBANE_GUARDIAN
};
