use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Tap all creatures with toughness 2 or less" (CR 701.26a, 208.1): every such creature on the battlefield as the ability resolves,
/// whoever controls it, tapped together.
fn tap_all_creatures_with_toughness_two_or_less(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let mut small = effects::creatures_on_the_battlefield(&*g);
    small.retain(|&id| g.chars(id).toughness.is_some_and(|toughness| toughness <= 2));
    g.tap_together(&small);
    Ok(())
}

/// "All other creatures lose flying until end of turn" (CR 611.2a, 611.2c): every creature but this one.
fn all_other_creatures_lose_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_where_lose_until_end_of_turn(g, item, Keywords::of(&[Keyword::Flying]), |id| id != item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}"), tap_all_creatures_with_toughness_two_or_less, "{3}{U}: Tap all creatures with toughness 2 or less."),
        ability(cost("{3}{U}"), all_other_creatures_lose_flying, "{3}{U}: All other creatures lose flying until end of turn."),
    ],
    ..oracle::THUNDERCLOUD_ELEMENTAL
};
