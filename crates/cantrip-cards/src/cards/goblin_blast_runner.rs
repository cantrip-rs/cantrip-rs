use cantrip_api::*;
use cantrip_mechanics::{history, statics};
use cantrip_oracle as oracle;

/// "as long as you sacrificed a permanent this turn" (CR 611.3a, 701.21a): only the creature itself, asked whenever characteristics
/// are computed, of its controller; whether it was there when the permanent was sacrificed doesn't matter.
fn itself_while_you_sacrificed_this_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    affected == source && history::sacrificed_this_turn(q.state(), q.history(), q.state().obj(source).controller, |_| true)
}

const TEXT: &str = "This creature gets +2/+0 and has menace as long as you sacrificed a permanent this turn.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, itself_while_you_sacrificed_this_turn, statics::have_menace, TEXT),
        static_ability(Layer::PtModify, itself_while_you_sacrificed_this_turn, statics::plus_pt::<2, 0>, TEXT).continues(),
    ],
    ..oracle::GOBLIN_BLAST_RUNNER
};
