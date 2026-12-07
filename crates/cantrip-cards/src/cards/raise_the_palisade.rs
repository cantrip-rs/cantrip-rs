use cantrip_api::*;
use cantrip_mechanics::chosen_type;
use cantrip_oracle as oracle;

/// "Choose a creature type. Return all creatures that aren't of the chosen type to their owners' hands." The type is
/// chosen as the spell resolves (CR 608.2d); the creatures are judged after (CR 608.2c) and returned together, each to
/// its owner's hand (CR 400.3); a token that leaves the battlefield ceases to exist (CR 111.7).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = chosen_type::creature_type_now(g, you, item.object)?;
    let returning: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let c = g.chars(id);
            c.is(CardType::Creature) && !c.has_subtype(chosen)
        })
        .collect();
    g.return_to_hand(&returning);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::RAISE_THE_PALISADE
};
