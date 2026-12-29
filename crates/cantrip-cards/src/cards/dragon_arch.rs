use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

/// "You may put a multicolored creature card from your hand onto the battlefield." (CR 608.2d, 105.2b): a creature card of two
/// or more colors, as it is in the hand (a devoid card has none, CR 702.114a; a split card has both halves' colors, CR 709.4).
fn put_multicolored_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Creature) && c.colors.0.count_ones() >= 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}").and(TAP),
        put_multicolored_creature,
        "{2}, {T}: You may put a multicolored creature card from your hand onto the battlefield.",
    )],
    ..oracle::DRAGON_ARCH
};
