use cantrip_api::*;
use cantrip_mechanics::{effects, players, statics::plus_pt, triggers};
use cantrip_oracle as oracle;

/// "Any opponent may sacrifice a creature of their choice. If no one does, transform this creature" (CR 101.4, 608.2c, 701.21a, 701.27a).
fn any_opponent_may_sacrifice_or_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = players::any_opponent_may_sacrifice_a_creature(g, item)?;
    g.end_sentence();
    if !sacrificed {
        effects::transform_self(g, item)?;
    }
    Ok(())
}

/// "This creature gets +2/+0 as long as an opponent controls a Human" (CR 604.1, 613.4c). "Human" is read through this
/// creature's own words (CR 612.2).
fn itself_while_an_opponent_controls_a_human(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let human = q.words(source).subtype(Subtype::Human);
    source == affected
        && q.state().opponents(q.controller(source)).any(|opponent| {
            q.state().battlefield().iter().any(|&id| q.controller(id) == opponent && q.chars(id).has_subtype(human))
        })
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_while_an_opponent_controls_a_human,
        plus_pt::<2, 0>,
        "This creature gets +2/+0 as long as an opponent controls a Human.",
    )],
    ..oracle::MALICIOUS_INVADER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        any_opponent_may_sacrifice_or_transform,
        "At the beginning of your upkeep, any opponent may sacrifice a creature of their choice. If no one does, transform this creature.",
    )],
    back: Some(&BACK),
    ..oracle::INNOCENT_TRAVELER
};
