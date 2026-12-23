use cantrip_api::*;
use cantrip_oracle as oracle;

/// "During each opponent's end step, you may cast spells as though they had flash" (CR 601.3b, 513.1): its controller's spells,
/// cast only during an end step (CR 513.1) whose turn belongs to an opponent of its controller.
fn spells_you_cast_in_an_opponents_end_step(q: &dyn Query, asker: &Asker, _: ObjectId, caster: PlayerId) -> bool {
    let turn = &q.state().turn;
    caster == asker.controller && turn.active != asker.controller && turn.step() == Step::End
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[spells_you_cast_in_an_opponents_end_step],
    ..oracle::FINAL_WORD_PHANTOM
};
