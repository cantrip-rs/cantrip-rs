use cantrip_api::*;
use cantrip_mechanics::{choose, commander, select};
use cantrip_oracle as oracle;

/// "You draw X cards and you lose X life, where X is the mana value of a commander you own on the battlefield or in the
/// command zone." (CR 903.3, 202.3, 608.2d): with several, one is chosen as the spell resolves (the ruling); with none, X is 0.
fn study(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let commanders: Vec<ObjectId> = commander::on_battlefield_or_in_command_zone(g, you).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, commanders, select::cards(select::exactly(1)))?;
    let x = chosen.first().map_or(0, |&id| g.mana_value(id));
    g.draw(you, x);
    g.lose_life(you, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], study), ..oracle::STINGING_STUDY };
