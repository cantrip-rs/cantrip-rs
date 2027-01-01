use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Goblin creatures attack each combat if able" (CR 508.1d): everyone's (the ruling), a rule of this enchantment's about them and no
/// ability they have (CR 613.11). The word is read through this card's text (CR 612.2); only creatures are ever asked to attack.
fn goblins_attack_if_able(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.chars(creature).has_subtype(q.words(asker.source).subtype(Subtype::Goblin))
}

/// "Create a 1/1 red Goblin creature token with haste" (CR 111.1, 702.10).
fn goblin_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::GOBLIN_HASTE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    attack_requirements: &[goblins_attack_if_able],
    abilities: &[triggered(triggers::YOUR_UPKEEP, goblin_with_haste, "At the beginning of your upkeep, create a 1/1 red Goblin creature token with haste.")],
    ..oracle::GOBLIN_ASSAULT
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN_HASTE];
