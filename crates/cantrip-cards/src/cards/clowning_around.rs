use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 white Clown Robot artifact creature tokens, then roll a six-sided die. If the result is equal to or less
/// than the number of Robots you control, create a 1/1 white Clown Robot artifact creature token." (CR 111.1, 706.2): the
/// Robots are counted after the roll, the two new ones among them.
fn clowns_and_a_roll(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CLOWN_ROBOT, 2)?;
    g.end_sentence();
    let result = g.roll_die(item.controller, 6).result;
    let robot = g.words(item.object).subtype(Subtype::Robot);
    let robots = permanents_with_subtype_you_control(g, item.controller, robot);
    g.end_sentence();
    if result <= robots as i32 {
        tokens::create(g, item.controller, &tokens::CLOWN_ROBOT, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], clowns_and_a_roll), ..oracle::CLOWNING_AROUND };

pub static EXTRA: &[&CardDef] = &[&tokens::CLOWN_ROBOT];
