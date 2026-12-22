use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, sacrifice a creature." (CR 608.2, 701.21a).
fn sacrifice_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |c| c.is(CardType::Creature)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            sacrifice_creature,
            "When Commander Greven il-Vec enters, sacrifice a creature.",
        ),
    ],
    ..oracle::COMMANDER_GREVEN_IL_VEC
};
