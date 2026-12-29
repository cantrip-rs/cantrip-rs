use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Destroy all nonartifact, nonblack creatures. They can't be regenerated" (CR 701.8a, 701.19c, 101.4): the color word read
/// through the words of this creature's text (CR 612.2).
fn destroy_nonartifact_nonblack_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| (targets::NONARTIFACT_NONBLACK_CREATURE.filter)(g, &asker, Target::Object(id)))
        .collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        destroy_nonartifact_nonblack_creatures,
        "When this creature enters, if you cast it from your hand, destroy all nonartifact, nonblack creatures. They can't be regenerated.",
    )
    .condition(history::if_you_cast_it_from_your_hand)],
    ..oracle::REIVER_DEMON
};
