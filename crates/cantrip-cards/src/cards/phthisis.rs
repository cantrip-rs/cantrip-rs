use cantrip_api::*;
use cantrip_mechanics::{suspend, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. Its controller loses life equal to its power plus its toughness." (CR 701.8a, 119.3). The power and
/// toughness are the creature's as it last existed on the battlefield, so they are read before it is destroyed (CR 608.2h). A sum below 0
/// is no life lost (CR 107.1b). An illegal target means the spell does nothing (CR 608.2b).
fn destroy_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(id) = targets::object(g, item, 0) else {
        return Ok(());
    };
    let c = g.chars(id);
    let life = (c.power.unwrap_or(0) + c.toughness.unwrap_or(0)).max(0);
    let controller = g.controller(id);
    g.destroy(id);
    g.end_sentence();
    g.lose_life(controller, life);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_and_lose_life),
    abilities: &[suspend::ability(mana("{1}{B}"), "Suspend 5\u{2014}{1}{B}")],
    suspend: Some(SuspendDef { count: 5, cost: mana("{1}{B}") }),
    ..oracle::PHTHISIS
};
