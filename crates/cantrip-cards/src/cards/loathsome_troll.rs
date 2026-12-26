use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Roll a d20. Activate only if this card is in your graveyard." 1—9 | Put this card on top of your library. 10—19 | Return this card
/// to your hand. 20 | Return this card to the battlefield tapped. The ability functions only in its owner's graveyard (CR 113.6m), so
/// the card is still there as the ability resolves (CR 400.7): an activation the card has left the graveyard for does nothing.
fn roll_from_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::put_this_on_top_of_library(g, item),
        10..=19 => effects::return_this_to_hand(g, item),
        20 => effects::return_this_card_to_battlefield_tapped(g, item),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}"), roll_from_graveyard, "{3}{G}: Roll a d20. Activate only if this card is in your graveyard. 1\u{2014}9 | Put this card on top of your library. 10\u{2014}19 | Return this card to your hand. 20 | Return this card to the battlefield tapped.").from(ZoneKind::Graveyard)],
    ..oracle::LOATHSOME_TROLL
};
