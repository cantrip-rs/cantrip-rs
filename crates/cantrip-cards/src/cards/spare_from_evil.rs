use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures you control gain protection from non-Human creatures until end of turn." (CR 702.16a, 611.2c): the creatures you
/// control as it resolves, none that enters or comes under your control later (the ruling). A creature that is a Human in
/// addition to other types is no "non-Human creature" (the ruling); "Human" is read through this spell's words (CR 612.2).
fn spare(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::ProtectionFromCreaturesWithout(human), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], spare), ..oracle::SPARE_FROM_EVIL };
