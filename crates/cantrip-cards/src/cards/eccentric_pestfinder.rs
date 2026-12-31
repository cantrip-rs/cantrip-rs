use cantrip_api::*;
use cantrip_mechanics::{history, prepare, tokens, triggers};
use cantrip_oracle as oracle;

/// "For each opponent, you create a 1/1 black and green Pest creature token" (CR 111.1, 608.2c): all made at once, one for
/// each opponent the caster has as this resolves.
fn a_pest_for_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents = g.state().opponents(item.controller).count() as u32;
    tokens::create(g, item.controller, &tokens::PEST, opponents)?;
    Ok(())
}

/// Eccentric Pestfinder's prepare spell (CR 723): not a card here, only ever a copy.
pub static TURN_STONES: CardDef = CardDef {
    name: "Turn Stones",
    cost: mana("{B}{G}"),
    types: TypeSet::of(&[CardType::Sorcery]),
    spell: spell(&[], a_pest_for_each_opponent),
    text: "For each opponent, you create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"",
    ..CardDef::BLANK
};

/// "At the beginning of each end step, if you gained life this turn, this creature becomes prepared." (CR 603.4, 723.3a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        prepare::become_prepared,
        "At the beginning of each end step, if you gained life this turn, this creature becomes prepared.",
    )
    .condition(history::you_gained_life_this_turn)],
    prepare: Some(&TURN_STONES),
    ..oracle::ECCENTRIC_PESTFINDER
};

pub static EXTRA: &[&CardDef] = &[&TURN_STONES, &tokens::PEST];
