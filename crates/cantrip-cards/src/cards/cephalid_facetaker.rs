use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

const BECOME_COPY: Question = Question::new("Copy", "become a copy of that creature until end of turn?", "It's 1/4 and can't be blocked", "Become a copy", "Keep current form");

/// "Except it's 1/4 and has 'This creature can't be blocked'" (CR 707.9a-b). This ability is not kept, but the copy is over
/// before the next combat of its controller's.
fn may_become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exception = |copied: Copiable| copied.sized(1, 4).with_keyword(Keyword::CantBeBlocked);
    copy::this_may_become_a_copy_of_target(g, item, exception, Duration::EndOfTurn, &BECOME_COPY).map(|_| ())
}

/// "This creature can't be blocked" is a core keyword.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        may_become_a_copy,
        "At the beginning of combat on your turn, you may have this creature become a copy of another target creature until end of turn, except it's 1/4 and has \"This creature can't be blocked.\"",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::CEPHALID_FACETAKER
};
