use cantrip_api::*;
use cantrip_mechanics::amass::amass;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Draw two cards, then amass Zombies X, where X is the number of cards in your hand." (CR 121.1, 701.47a): X is read after the
/// draw; with no Army and X zero, the 0/0 Army is made and dies. "This spell can't be countered" is the JSON keyword.
fn draw_then_amass_by_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    let x = g.state().zone(Zone::hand(item.controller)).len() as i32;
    amass(g, item.controller, item.object, &tokens::ZOMBIE_ARMY, Subtype::Zombie, x)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_then_amass_by_hand),
    ..oracle::COMMENCE_THE_ENDGAME
};
