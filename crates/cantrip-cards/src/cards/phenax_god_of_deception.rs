use cantrip_api::*;
use cantrip_mechanics::{devotion, statics, targets};
use cantrip_oracle as oracle;

/// "Target player mills X cards, where X is this creature's toughness." (CR 701.17a, 608.2h): the toughness as this resolves, or as
/// the creature last existed; a Phenax that is no creature has none (the rulings).
fn mill_cards_equal_to_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let toughness = g.chars(item.object).toughness.unwrap_or(0).max(0) as u32;
    g.mill(player, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[ability(TAP, mill_cards_equal_to_its_toughness, "{T}: Target player mills X cards, where X is this creature's toughness.")
        .targets(&[targets::PLAYER])],
    statics: &[
        devotion::not_a_creature_below::<{ (1 << Color::Blue as u8) | (1 << Color::Black as u8) }, 7>(
            "As long as your devotion to blue and black is less than seven, Phenax isn't a creature.",
        ),
        static_ability(
            Layer::Ability,
            statics::your_creatures,
            statics::grant_delayed_ability,
            "Creatures you control have \"{T}: Target player mills X cards, where X is this creature's toughness.\"",
        ),
    ],
    ..oracle::PHENAX_GOD_OF_DECEPTION
};
