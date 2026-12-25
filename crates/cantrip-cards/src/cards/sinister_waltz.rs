use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Choose three target creature cards in your graveyard. Return two of them at random to the battlefield and put the other on the
/// bottom of your library" (CR 601.2c, 608.2b): of the targets still legal, two chosen at random return together, or all of them
/// if only one or two are left, and then none goes to the bottom (the ruling).
fn return_two_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut legal = targets::legal_objects(g, item);
    let mut returning = Vec::new();
    for _ in 0..legal.len().min(2) {
        let index = g.choose_at_random(legal.len());
        returning.push((legal.remove(index), item.controller));
    }
    g.put_all_onto_battlefield(&returning)?;
    g.put_into_library(&legal, LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(3, 3)], return_two_at_random),
    ..oracle::SINISTER_WALTZ
};
