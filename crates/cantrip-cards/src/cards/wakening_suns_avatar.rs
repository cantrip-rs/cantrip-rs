use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "If you cast it from your hand" (CR 603.4, 601.2a, 109.5), the trigger's intervening "if", asked as it triggers and again as it
/// resolves: the ability's controller cast the spell this permanent was, from their own hand (`history::you_cast_it_from_your_hand`).
/// One put onto the battlefield without being cast (Show and Tell, the ruling) or cast from the command zone does nothing; a Clone
/// cast from your hand as a copy of it was cast so, and its copy of the ability does it (the ruling).
fn you_cast_it_from_your_hand(q: &dyn Query, asker: &Asker) -> bool {
    history::you_cast_it_from_your_hand(q, asker.source, asker.controller)
}

/// "Destroy all non-Dinosaur creatures" (CR 701.8a, 608.2c, 612): every creature on the battlefield, whoever controls it, that is
/// not of the creature type its text names - "Dinosaur" read through the source's words, so a text-changing effect changes which
/// are spared - judged as the ability resolves, and destroyed at once. It spares itself as long as it is still a Dinosaur.
fn destroy_all_non_dinosaur_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dinosaur = g.words(item.object).subtype(Subtype::Dinosaur);
    let doomed: Vec<ObjectId> =
        effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).has_subtype(dinosaur)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        destroy_all_non_dinosaur_creatures,
        "When this creature enters, if you cast it from your hand, destroy all non-Dinosaur creatures.",
    )
    .condition(you_cast_it_from_your_hand)],
    ..oracle::WAKENING_SUNS_AVATAR
};
