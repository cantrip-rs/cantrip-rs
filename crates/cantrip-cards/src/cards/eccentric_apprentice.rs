use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers};
use cantrip_oracle as oracle;

/// "Becomes a Bird with base power and toughness 1/1 and flying until end of turn" (CR 611.2, 205.1a): its creature types are
/// replaced, its other types and its abilities kept.
fn becomes_a_one_one_flying_bird(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let bird = g.words(item.object).subtype(Subtype::Bird);
    instruction(g, |g| {
        for kind in [EffectKind::SetCreatureType(bird), EffectKind::SetPt(1, 1), EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying]))] {
            g.add_effect(item.object, creature, kind, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::venture_into_the_dungeon, "When this creature enters, venture into the dungeon."),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            becomes_a_one_one_flying_bird,
            "At the beginning of combat on your turn, if you've completed a dungeon, up to one target creature becomes a Bird with base power and toughness 1/1 and flying until end of turn.",
        )
        .targets(&[targets::CREATURE.optional()])
        .condition(|q, asker| history::completed_a_dungeon(q, asker.controller)),
    ],
    ..oracle::ECCENTRIC_APPRENTICE
};
