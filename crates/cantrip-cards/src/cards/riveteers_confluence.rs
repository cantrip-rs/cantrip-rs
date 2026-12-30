use cantrip_api::*;
use cantrip_mechanics::{effects, hand, select};
use cantrip_oracle as oracle;

/// "Riveteers Confluence deals 1 damage to each creature and planeswalker you don't control." (CR 120.2, 306.8): one damage event.
fn damage_what_you_dont_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::damage_each_creature_and_planeswalker_where(g, item, 1, |g, id| g.controller(id) != you);
    Ok(())
}

/// "You may put a land card from your hand or graveyard onto the battlefield tapped." (CR 608.2d, 614.1c): chosen as it resolves,
/// or none. It is not a land play (CR 305.2).
fn may_put_a_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_from_hand_or_graveyard_onto_battlefield_tapped(g, item.controller, item.object, select::LAND_CARD)?;
    Ok(())
}

/// Choose three; you may choose the same mode more than once (CR 700.2d). The modes run in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::draw_a_card_and_lose_1_life, "You draw a card and you lose 1 life."),
    mode(damage_what_you_dont_control, "Riveteers Confluence deals 1 damage to each creature and planeswalker you don't control."),
    mode(may_put_a_land_tapped, "You may put a land card from your hand or graveyard onto the battlefield tapped."),
])
.choose(3, 3)
.repeat();

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::RIVETEERS_CONFLUENCE };
