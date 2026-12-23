use cantrip_api::*;
use cantrip_mechanics::{regenerate, sacrifice_chosen, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, sacrifice a creature.": whichever creature its
/// controller chooses of those they control, this one among them. It is moved to the
/// graveyard, not destroyed (CR 701.21a).
fn sacrifice_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Creature)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, sacrifice_creature, "At the beginning of your upkeep, sacrifice a creature."),
        ability(sacrifice(1, targets::filters::creature), regenerate::this_effect, "Sacrifice a creature: Regenerate this creature."),
    ],
    ..oracle::DEVOURING_STROSSUS
};
