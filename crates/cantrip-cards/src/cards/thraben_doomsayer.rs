use cantrip_api::*;
use cantrip_mechanics::{statics::{other_creatures_you_control, plus_pt}, tokens};
use cantrip_oracle as oracle;

/// "{T}: Create a 1/1 white Human creature token." (CR 602.2, 111.1).
fn make_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN, 1)?;
    Ok(())
}

/// "Fateful hour \u{2014} As long as you have 5 or less life, other creatures you control get +2/+2" (CR 613.4c, 207.2c): the
/// life total is that of whoever controls the source as the layers are computed, so the bonus turns on and off with it.
fn other_creatures_while_fateful_hour(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(q, source, affected, so_far) && q.state().player(q.controller(source)).life <= 5
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, make_human, "{T}: Create a 1/1 white Human creature token.")],
    statics: &[static_ability(
        Layer::PtModify,
        other_creatures_while_fateful_hour,
        plus_pt::<2, 2>,
        "Fateful hour \u{2014} As long as you have 5 or less life, other creatures you control get +2/+2.",
    )],
    ..oracle::THRABEN_DOOMSAYER
};
