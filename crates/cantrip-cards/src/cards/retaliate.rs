use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Destroy all creatures that dealt damage to you this turn." (CR 701.8a, 608.2c): every creature on the battlefield as the spell
/// resolves that dealt its controller damage this turn, whoever controls it now, destroyed at once.
fn destroy_all_creatures_that_dealt_damage_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| history::dealt_damage_to_player_this_turn(g.history(), id, item.controller))
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_all_creatures_that_dealt_damage_to_you),
    ..oracle::RETALIATE
};
