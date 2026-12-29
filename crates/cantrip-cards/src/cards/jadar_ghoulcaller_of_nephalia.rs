use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you control no creatures with decayed" (CR 603.4, 702.147a): the intervening "if", asked as the end step begins and
/// again as the ability resolves, of the keywords the layers give now.
fn no_creature_with_decayed(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller)
        .into_iter()
        .any(|id| q.chars(id).is(CardType::Creature) && q.chars(id).has(Keyword::Decayed))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        tokens::create_a_decayed_zombie,
        "At the beginning of your end step, if you control no creatures with decayed, create a 2/2 black Zombie creature token with decayed.",
    )
    .condition(no_creature_with_decayed)],
    ..oracle::JADAR_GHOULCALLER_OF_NEPHALIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_DECAYED];
