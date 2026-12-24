use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature leaves the battlefield, sacrifice a creature" (CR 603.2, 701.21a): its controller chooses one creature they
/// control, or takes the only one there is. This creature has already left, so it is not among them.
fn sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Creature)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_LEAVES, sacrifice_a_creature, "When this creature leaves the battlefield, sacrifice a creature.")],
    ..oracle::SERVANT_OF_VOLRATH
};
