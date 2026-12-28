use cantrip_api::*;
use cantrip_mechanics::{attractions, copy, targets};
use cantrip_oracle as oracle;

/// "Choose target creature you control. Each other creature you control becomes a copy of that creature until end of turn,
/// except it isn't legendary." The copies are of the copiable values of the chosen creature as the ability resolves (CR
/// 707.2), without the legendary supertype (CR 205.4a, `nonlegendary`); the creatures that become copies are those you
/// control as it resolves (CR 611.2c), and the chosen creature itself is unchanged. Nothing if the target is no longer legal
/// (CR 608.2b: the core doesn't resolve it).
fn become_copies_of_the_chosen_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(original) = targets::object(g, item, 0) else { return Ok(()) };
    let copied = g.copiable_values(original);
    let others: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != original && g.controller(id) == item.controller && g.chars(id).is(CardType::Creature))
        .collect();
    copy::become_copies(g, item.object, &others, copied, copied.nonlegendary(), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[attractions::visit(
        become_copies_of_the_chosen_creature,
        "Visit \u{2014} Choose target creature you control. Each other creature you control becomes a copy of that creature until end of turn, except it isn't legendary.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::HALL_OF_MIRRORS
};
