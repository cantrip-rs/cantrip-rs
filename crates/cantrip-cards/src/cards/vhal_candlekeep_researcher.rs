use cantrip_api::*;
use cantrip_oracle as oracle;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Add an amount of {C} equal to Vhal's toughness" (CR 106.1, 107.1b): its toughness as the ability resolves, which adds nothing if
/// it is 0 or less.
fn add_colorless_equal_to_toughness(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let toughness = g.chars(asker.source).toughness.unwrap_or(0).max(0) as u32;
    g.add_mana(asker.controller, Mana::C, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_by(add_colorless_equal_to_toughness).only_for(ManaRestriction::NOT_SPELLS_FROM_HAND),
        "{T}: Add an amount of {C} equal to Vhal's toughness. This mana can't be spent to cast spells from your hand.",
    )],
    ..oracle::VHAL_CANDLEKEEP_RESEARCHER
};
