use cantrip_api::*;
use cantrip_mechanics::{history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a -0/-1 counter on this creature and create a 0/1 white Deserter creature token" (CR 122.1, 111.1): the counter goes on
/// the creature the trigger is from, the token under the controller of the trigger.
fn shrink_and_create_a_deserter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Plus0Minus1, 1);
    tokens::create(g, item.controller, &DESERTER, 1)?;
    Ok(())
}

/// A 0/1 white Deserter creature token (CR 111.4).
pub static DESERTER: CardDef = CardDef {
    has_cost: false,
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(1),
    ..token!(Deserter)
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::END_OF_COMBAT,
        shrink_and_create_a_deserter,
        "At end of combat, if this creature attacked or blocked this combat, put a -0/-1 counter on this creature and create a 0/1 white Deserter creature token.",
    )
    .condition(history::attacked_or_blocked_this_combat)],
    ..oracle::KJELDORAN_HOME_GUARD
};

pub static EXTRA: &[&CardDef] = &[&DESERTER];
