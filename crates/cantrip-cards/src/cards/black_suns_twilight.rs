use cantrip_api::*;
use cantrip_mechanics::{library, pump, select, targets};
use cantrip_oracle as oracle;

/// "Up to one target creature gets -X/-X until end of turn. If X is 5 or more, return a creature card with mana value X or less
/// from your graveyard to the battlefield tapped." (CR 107.3a, 608.2b, 608.2d): the card is not targeted and is chosen as the
/// spell resolves. With an illegal target the spell does not resolve at all; with none chosen it returns the card all the same
/// (the rulings).
fn twilight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x;
    if let Some(creature) = targets::object(g, item, 0) {
        pump(g, item.object, creature, -(x as i32), -(x as i32));
    }
    g.end_sentence();
    if x >= 5 {
        let rule = select::creature_cards(select::as_many_as_can(1)).with(select::mana_value_at_most(x));
        library::put_a_card_from_your_graveyard_onto_the_battlefield(g, item, rule, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[up_to_one(targets::creature_filter)], twilight), ..oracle::BLACK_SUNS_TWILIGHT };
