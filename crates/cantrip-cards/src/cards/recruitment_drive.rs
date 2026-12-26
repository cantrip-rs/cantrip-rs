use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Roll a d20." 1—9 two 1/1 white Soldiers, 10—19 two 2/2 white Knights, 20 three 2/2 white Knights.
fn recruit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => tokens::create(g, item.controller, &tokens::SOLDIER, 2).map(drop),
        10..=19 => tokens::create(g, item.controller, &tokens::KNIGHT_2_2_WHITE, 2).map(drop),
        20 => tokens::create(g, item.controller, &tokens::KNIGHT_2_2_WHITE, 3).map(drop),
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], recruit),
    ..oracle::RECRUITMENT_DRIVE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER, &tokens::KNIGHT_2_2_WHITE];
