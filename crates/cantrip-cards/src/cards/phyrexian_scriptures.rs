use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// II: "Destroy all nonartifact creatures." Every creature on the battlefield as the chapter resolves that is not an artifact then,
/// its types read through the layers (CR 608.2c, 613.1d), whoever controls it, destroyed at once (CR 701.8a).
fn destroy_all_nonartifact_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).is(CardType::Artifact)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::plus_one_counter_on_target_that_becomes_an_artifact, "I \u{2014} Put a +1/+1 counter on up to one target creature. That creature becomes an artifact in addition to its other types.")
            .targets(&[targets::CREATURE.optional()]),
        chapter(2, destroy_all_nonartifact_creatures, "II \u{2014} Destroy all nonartifact creatures."),
        chapter(3, effects::exile_all_opponents_graveyards, "III \u{2014} Exile all opponents' graveyards."),
    ],
    ..oracle::PHYREXIAN_SCRIPTURES
};
