use cantrip_api::*;
use cantrip_mechanics::{devotion::devotion, effects::gain_until_end_of_turn, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// X, "your devotion to black" (CR 700.5), black read through the words of this card's text (CR 612.2).
fn your_devotion_to_black(q: &dyn Query, asker: &Asker) -> u32 {
    devotion(q, asker.controller, q.words(asker.source).color(Color::Black))
}

/// "Up to X target creatures each gain intimidate and haste until end of turn" (CR 611.2a): the number of targets is settled as the
/// ability goes on the stack (`counted_by`, the ruling); each target still legal as it resolves gains both (CR 608.2b).
fn targets_gain_intimidate_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    instruction(g, |g| {
        for &creature in &creatures {
            gain_until_end_of_turn(g, item.object, creature, Keyword::Intimidate);
            gain_until_end_of_turn(g, item.object, creature, Keyword::Haste);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        targets_gain_intimidate_and_haste,
        "When this creature enters, up to X target creatures each gain intimidate and haste until end of turn, where X is your devotion to black.",
    )
    .targets(&[targets::CREATURE.between(0, TargetSpec::COUNTED)])
    .counted_by(your_devotion_to_black)],
    ..oracle::MOGISS_MARAUDER
};
