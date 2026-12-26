use cantrip_api::*;
use cantrip_mechanics::{exile_target, targets, tokens};
use cantrip_oracle as oracle;

/// A 4/4 green Ox creature token (CR 111.4, 205.3m).
pub static OX: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    ..token!(Ox)
};

/// A 2/2 green Boar creature token (CR 111.4, 205.3m).
pub static BOAR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Boar)
};

/// "Exile target creature, then roll a d20." Its controller is read before the exile, as the creature leaves (CR 608.2h):
/// the token goes to the player who controlled the creature. An illegal target when the spell resolves means nothing happens,
/// no roll included (CR 608.2b). 1—9 makes a 4/4 green Ox, 10—19 a 2/2 green Boar, 20 a 0/1 white Goat.
fn exile_then_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = g.state().target(item, 0) else { return Ok(()) };
    let its_controller = g.controller(creature);
    if !exile_target(g, item, 0) {
        return Ok(());
    }
    match g.roll_die(item.controller, 20).result {
        1..=9 => tokens::create(g, its_controller, &OX, 1),
        10..=19 => tokens::create(g, its_controller, &BOAR, 1),
        20 => tokens::create(g, its_controller, &tokens::GOAT, 1),
        _ => return Ok(()),
    }
    .map(drop)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], exile_then_token),
    ..oracle::CONTRABAND_LIVESTOCK
};

pub static EXTRA: &[&CardDef] = &[&OX, &BOAR, &tokens::GOAT];
