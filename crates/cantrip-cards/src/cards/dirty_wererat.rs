use cantrip_api::*;
use cantrip_mechanics::{regenerate, statics::{itself_with_threshold, plus_pt}, threshold};
use cantrip_oracle as oracle;

/// "This creature can't block" while threshold holds (CR 207.2c, 509.1b): a blocker that is this creature is refused a block.
fn this_cant_block_with_threshold(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    source != blocker || !threshold(q, q.controller(source))
}

pub static CARD: CardDef = CardDef {
    block_rules: &[this_cant_block_with_threshold],
    abilities: &[ability(cost("{B}").and(discard_cards(1)), regenerate::this_effect, "{B}, Discard a card: Regenerate this creature.")],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<2, 2>,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and can't block.",
    )],
    ..oracle::DIRTY_WERERAT
};
