use cantrip_api::*;
use cantrip_mechanics::{choose, effects, scry, tokens::{self, TREASURE}};
use cantrip_oracle as oracle;

/// "If the {2}{U} cost was paid, you draw three cards, then an opponent creates two Treasure tokens and they scry 2. If that
/// cost wasn't paid, you draw X cards." The opponent is chosen as the spell resolves (CR 608.2d), and asked only when there are
/// several (the rulings). The scry is the opponent's own (CR 701.22a), so it goes to that player, not the controller.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.way == 1 {
        effects::draw(g, item, 3)?;
        if let Some(player) = choose::an_opponent(g, item.controller, item.object, "creates two Treasure tokens and scries 2", 0)? {
            tokens::create(g, player, &TREASURE, 2)?;
            scry(g, player, item.object, 2)?;
        }
    } else {
        effects::draw(g, item, item.x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[way(cost("{2}{U}"), ZoneKind::Hand, "You may pay {2}{U} rather than pay this spell's mana cost.")],
    ..oracle::INGENIOUS_MASTERY
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
