use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Red spells cost {2} more to cast." (CR 601.2f): any red spell, whoever casts it; "red" is read through Chill's words (CR 612).
fn red_spells_cost_2_more(q: &dyn Query, source: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    if q.chars(spell).colors.has(q.words(source).color(Color::Red)) { CostDelta::more(2) } else { CostDelta::NONE }
}

pub static CARD: CardDef = CardDef { cost_changes: &[red_spells_cost_2_more], ..oracle::CHILL };
