use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Volcanic Torrent deals X damage to each creature and planeswalker your opponents control, where X is the number of spells
/// you've cast this turn" (CR 120.3, 608.2c): X is counted as it resolves, the Torrent itself among the spells you cast (CR 601.2i),
/// and each creature and planeswalker an opponent controls is dealt its damage together. Cascade is its own trigger, on cast.
fn deal_x_to_their_creatures_and_planeswalkers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = u32::try_from(g.history().casts_by(you).count()).unwrap_or(u32::MAX);
    effects::damage_each_creature_and_planeswalker_where(g, item, x, |q, id| q.controller(id) != you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::CASCADE],
    spell: spell(&[], deal_x_to_their_creatures_and_planeswalkers),
    ..oracle::VOLCANIC_TORRENT
};
