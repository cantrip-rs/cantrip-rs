use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Roll a d20 and add the number of cards in your hand. 1—14 | Draw X cards. 15+ | Scry X, then draw X cards": the cards in hand are a
/// modifier, part of the roll's result (CR 706.2), counted as the die is rolled, with the spell itself on the stack.
fn diviners_portent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).len() as i32;
    match g.roll_die_modified(item.controller, 20, hand).result {
        1..=14 => effects::draw(g, item, item.x),
        15.. => {
            effects::scry(g, item, item.x as usize)?;
            effects::draw(g, item, item.x)
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], diviners_portent), ..oracle::DIVINERS_PORTENT };
