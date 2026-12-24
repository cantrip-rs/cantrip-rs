use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{X}{U}, {T}, Discard two cards: Return X target creatures to their owners' hands." (CR 107.3, 601.2b-c): X is announced
/// as the cost is paid, and the X targets are chosen after it (`counted`, `targets_after_x`). Each returns to its owner's
/// hand (CR 400.3) as the ability resolves, and only the targets still legal are returned (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}{U}").and(TAP).and(discard_cards(2)),
        effects::return_each_target_to_hand,
        "{X}{U}, {T}, Discard two cards: Return X target creatures to their owners' hands.",
    )
    .targets(&[targets::CREATURE.counted()])
    .targets_after_x()],
    ..oracle::ALEXI_ZEPHYR_MAGE
};
