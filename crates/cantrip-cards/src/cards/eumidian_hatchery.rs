use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Add {B}. Put a hatchling counter on this land." (CR 605.1a, 605.3b): a mana ability, so the counter goes on as it resolves,
/// without using the stack.
fn add_black_and_put_a_counter(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    g.add_mana(asker.controller, Mana::B, 1);
    g.add_counters(asker.source, CounterKind::Hatchling, 1);
    Ok(())
}

/// "For each hatchling counter on it, create a 1/1 black Insect creature token with flying." (CR 608.2h, 603.10a): the counters
/// as the land last existed on the battlefield, all the tokens made at once.
fn hatch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::Hatchling).max(0) as u32;
    tokens::create(g, item.controller, &tokens::BLACK_FLYING_INSECT, counters)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP.and(life(1)), add(Mana::B).by(add_black_and_put_a_counter), "{T}, Pay 1 life: Add {B}. Put a hatchling counter on this land."),
        triggered(
            triggers::THIS_DIES,
            hatch,
            "When this land is put into a graveyard from the battlefield, for each hatchling counter on it, create a 1/1 black Insect creature token with flying.",
        ),
    ],
    ..oracle::EUMIDIAN_HATCHERY
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLACK_FLYING_INSECT];
