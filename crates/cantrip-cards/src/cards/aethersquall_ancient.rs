use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Pay eight {E}: Return all other creatures to their owners' hands. Activate only as a sorcery." (CR 602.2, 107.14, 608.2f): every
/// creature on the battlefield except this one, whoever controls it, goes to its owner's hand in one simultaneous move; a token
/// returned ceases to exist (CR 111.7).
fn return_all_other_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .collect();
    g.return_to_hand(&others);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::you_get_energy::<3>,
            "At the beginning of your upkeep, you get {E}{E}{E} (three energy counters).",
        ),
        ability(
            Cost::pay_energy(8),
            return_all_other_creatures,
            "Pay eight {E}: Return all other creatures to their owners' hands. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::AETHERSQUALL_ANCIENT
};
