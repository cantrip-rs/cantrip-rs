use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Choose any target, then mill three cards. This enchantment deals damage to that permanent or player equal to the greatest mana
/// value among the milled cards." (CR 701.17a, 202.3): the target is chosen as the ability is activated, and with it illegal as the
/// ability resolves nothing is milled (CR 608.2b, the ruling). A library of fewer cards mills what it has; with none milled, or
/// only cards of mana value 0, no damage is dealt (CR 120.8). A card put elsewhere than the graveyard by a replacement effect was
/// still milled if it is where it can be seen (CR 701.17c).
fn mill_three_then_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 3);
    g.end_sentence();
    let greatest = milled.iter().map(|&card| g.mana_value(card)).max().unwrap_or(0);
    g.damage(item.object, g.state().target(item, 0), greatest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{R}"),
        mill_three_then_damage,
        "{3}{R}: Choose any target, then mill three cards. This enchantment deals damage to that permanent or player equal to the greatest mana value among the milled cards.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HERETICS_PUNISHMENT
};
