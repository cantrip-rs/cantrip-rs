use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if you control a Human creature and a non-Human creature." (CR 601.2f, 118.7a): judged as the
/// cost is determined, the word Human read through this card's text (CR 612.2). No one creature is both.
fn less_with_a_human_and_a_non_human(q: &dyn Query, source: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let human = q.words(source).subtype(Subtype::Human);
    let (mut a_human, mut another_kind) = (false, false);
    for id in q.permanents_of(player) {
        let chars = q.chars(id);
        if chars.is(CardType::Creature) {
            if chars.has_subtype(human) {
                a_human = true;
            } else {
                another_kind = true;
            }
        }
    }
    if a_human && another_kind { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "Draw two cards." (CR 121.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 2)),
    own_cost_changes: &[less_with_a_human_and_a_non_human],
    ..oracle::OF_ONE_MIND
};
