use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// The Adventure, Swift End: "Destroy target creature or planeswalker. You lose 2 life." (CR 701.8, 119.3, 608.2b). Destroying comes
/// first, then the life is lost, whether or not the target was destroyed (an indestructible one is not, CR 702.12b). With its only
/// target illegal the spell does not resolve, so no life is lost.
fn destroy_target_and_lose_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.lose_life(item.controller, 2);
    Ok(())
}

/// The Adventure, Swift End (CR 716): one target, a creature or a planeswalker.
pub static SWIFT_END: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], destroy_target_and_lose_two_life),
    ..oracle::SWIFT_END
};

/// "When this creature dies, put it on the bottom of its owner's library." (CR 603.6c, 701.8, 400.7): the card
/// this creature became in the graveyard, while it is still there.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        |g, item| library::put_what_this_became_on_the_bottom(g, item).map(drop),
        "When this creature dies, put it on the bottom of its owner's library.",
    )],
    adventure: Some(&SWIFT_END),
    ..oracle::MURDEROUS_RIDER
};

pub static EXTRA: &[&CardDef] = &[&SWIFT_END];
