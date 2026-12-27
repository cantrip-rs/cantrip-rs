use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_you_control, plus_pt, source_has_threshold};
use cantrip_oracle as oracle;

/// "Threshold \u{2014} Other creatures you control get +2/+2 as long as there are seven or more cards in your graveyard."
/// (CR 207.2c, 604.1, 611.3a): the other creatures of the source's controller, while its own graveyard holds seven or more
/// cards, each asked again whenever characteristics are computed. Mindwhisker reads its controller's graveyard the same way.
fn other_creatures_while_you_have_threshold(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    other_creatures_you_control(q, source, affected, so_far) && source_has_threshold(q, source)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_creatures_while_you_have_threshold,
        plus_pt::<2, 2>,
        "Threshold \u{2014} Other creatures you control get +2/+2 as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::SILVER_SERAPH
};
