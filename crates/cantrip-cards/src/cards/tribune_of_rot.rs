use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, mill two cards. For each creature card milled this way, create a 1/1 green Saproling creature
/// token" (CR 701.17a, 603.2, 111.1). The count is of the creature cards this mill milled, wherever they went, read as the mill
/// resolves; a milled card that is not a creature makes no token. Zero creature cards milled makes none.
fn mill_two_then_a_saproling_for_each_creature_milled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill_result(item.controller, 2).milled;
    let creatures = {
        let q: &dyn Query = g;
        milled.iter().filter(|&&id| q.chars(id).is(CardType::Creature)).count()
    };
    tokens::create(g, item.controller, &tokens::SAPROLING, creatures as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        mill_two_then_a_saproling_for_each_creature_milled,
        "Whenever this creature attacks, mill two cards. For each creature card milled this way, create a 1/1 green Saproling creature token.",
    )],
    ..oracle::TRIBUNE_OF_ROT
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
