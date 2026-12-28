use cantrip_api::*;
use cantrip_mechanics::statics::base_pt;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const TEXT: &str = "Non-Horror creatures with slime counters on them lose all abilities and have base power and toughness 2/2.";

/// "Non-Horror creatures with slime counters on them" (CR 613.1f, 205.3m, 122.1): any player's, however the counters got
/// there (the 2021-09-24 ruling), Horror read as the earlier layers made it and through this card's text (CR 612.2).
fn slimed_non_horrors(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature)
        && !so_far.has_subtype(q.words(source).subtype(Subtype::Horror))
        && q.state().obj(affected).counters(CounterKind::Slime) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_ATTACKS,
        effects::put_counters_on_target::<{ CounterKind::Slime as usize }, 1>,
        "Whenever this creature enters or attacks, put a slime counter on up to one other target creature.",
    )
    .targets(&[up_to_one(targets::other_creature_filter)])],
    statics: &[
        loses_all_abilities(slimed_non_horrors, TEXT),
        static_ability(Layer::PtSet, slimed_non_horrors, base_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::SLUDGE_MONSTER
};
