use cantrip_api::*;
use cantrip_mechanics::{effects, land_cards_in_graveyard, triggers::{THIS_DIES, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "When this creature enters, discard any number of cards, then draw that many cards" (CR 701.9, 121.1, 603.6a): the player may
/// discard none, and draws as many as they discarded.
fn discard_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_any_number_then_draw(g, item.controller, item.object)
}

/// "When this creature dies, it deals X damage to each opponent and each planeswalker they control, where X is the number of land
/// cards in your graveyard" (CR 120.3, 603.10a, 608.2h): X is counted as the ability resolves, from your graveyard then, and
/// each opponent and each planeswalker they control is dealt X in one event each (CR 120.2). The source is the creature as it last
/// existed on the battlefield (CR 113.7a).
fn dies_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = count_u32(land_cards_in_graveyard(g, item.controller));
    effects::damage_each_opponent_and_each_planeswalker_they_control(g, item, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}"), effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Haste]).0 }>, "{1}{R}: Creatures you control get +1/+0 and gain haste until end of turn."),
        triggered(THIS_ENTERS, discard_then_draw, "When this creature enters, discard any number of cards, then draw that many cards."),
        triggered(THIS_DIES, dies_damage, "When this creature dies, it deals X damage to each opponent and each planeswalker they control, where X is the number of land cards in your graveyard."),
    ],
    ..oracle::CAVALIER_OF_FLAME
};
