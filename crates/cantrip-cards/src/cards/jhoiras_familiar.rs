use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Historic spells you cast cost {1} less to cast." (CR 601.2f, 118.7a, 700.6): an artifact, a legendary spell or a Saga, once
/// however many of them it is, and generic mana only. It works from the battlefield, so not for its own casting.
fn historic_spells_cost_one_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if player == q.controller(source) && triggers::is_historic(q, spell) => CostDelta::less(1),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[historic_spells_cost_one_less], ..oracle::JHOIRAS_FAMILIAR };
