use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Roll a d20. 1—9 Draw two cards. 10—19 Scry 2, then draw two cards. 20 Scry 3, then draw three cards." The roll is the
/// controller's (CR 706.2). Each scry is done in full before its draw (CR 701.22a, 608.2c).
fn contact_other_plane(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::draw(g, item, 2),
        10..=19 => {
            effects::scry_two(g, item)?;
            effects::draw(g, item, 2)
        }
        20 => {
            effects::scry(g, item, 3)?;
            effects::draw(g, item, 3)
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], contact_other_plane), ..oracle::CONTACT_OTHER_PLANE };
