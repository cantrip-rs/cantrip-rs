use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, kicker as kicked, targets};
use cantrip_oracle as oracle;

/// "Illuminate deals X damage to target creature. If this spell was kicked with its {2}{R} kicker, it deals X damage to that
/// creature's controller. If this spell was kicked with its {3}{U} kicker, you draw X cards" (CR 702.33f, 608.2c), in that order.
/// The controller is the creature's as the spell resolves, before it is dealt anything.
fn illuminate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let controller = targets::object(g, item, 0).map(|creature| g.controller(creature));
    damage_target(g, item, 0, item.x);
    if kicked::with_first(item)
        && let Some(controller) = controller
    {
        g.damage(item.object, Target::Player(controller), item.x);
    }
    if kicked::with_second(item) {
        effects::draw(g, item, item.x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{R}")),
    optional_cost: Some(kicked::and_or(cost("{3}{U}"))),
    labels: &["Cast without its {3}{U} kicker", "Kicker {3}{U}: you draw X cards"],
    spell: spell(&[targets::CREATURE], illuminate),
    ..oracle::ILLUMINATE
};
