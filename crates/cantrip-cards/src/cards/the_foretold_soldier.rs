use cantrip_api::*;
use cantrip_mechanics::{combat, foretell, triggers};
use cantrip_oracle as oracle;

/// "Exile it face down. It becomes foretold." (CR 702.143d): its owner may cast it for its foretell cost from the next turn on, whoever
/// controlled it (the ruling). One that has left the battlefield is a new object and stays where it is (CR 400.7).
fn exile_it_face_down_foretold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for exiled in g.exile_face_down(&[item.object], None) {
        foretell::become_foretold(g, exiled);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by more than one creature" (CR 509.1b): the most blockers it may have is one.
    keywords: Keywords::of(&[Keyword::CantBeBlockedByMoreThanOne]),
    must_be_blocked: &[combat::this_must_be_blocked_if_able],
    abilities: &[
        triggered(when(EventMask::DAMAGE, triggers::this_deals_damage), exile_it_face_down_foretold, "Whenever this creature deals damage, exile it face down. It becomes foretold.")
            .sums_per_subject(),
        foretell::ABILITY,
    ],
    foretell: Some(mana("{1}{G}")),
    ..oracle::THE_FORETOLD_SOLDIER
};
