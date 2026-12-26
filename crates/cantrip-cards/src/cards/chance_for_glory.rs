use cantrip_api::*;
use cantrip_mechanics::delayed::{LOSE_AT_THAT_END_STEP, extra_turn_then_lose};
use cantrip_oracle as oracle;

/// "Creatures you control gain indestructible. Take an extra turn after this one. At the beginning of that turn's end step, you lose the
/// game" (CR 611.2c, 702.12, 500.7, 603.7): the creatures controlled as it resolves have it for as long as they stay on the battlefield, and
/// one that comes later doesn't. The ability waits for the end step of the turn made here alone, so a turn that is skipped, or that ends
/// without that step, never makes it trigger (the 2018-10-05 rulings).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::Indefinite);
        }
    });
    extra_turn_then_lose(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    delayed: &[LOSE_AT_THAT_END_STEP],
    ..oracle::CHANCE_FOR_GLORY
};
