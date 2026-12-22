use cantrip_api::*;
use cantrip_mechanics::{emerge, history, targets::filters, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// A 2/2 white Alien creature token (CR 111.4, 205.3m).
pub static ALIEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Alien)
};

/// "If this creature's emerge cost was paid" and "the sacrificed creature" (CR 702.119a, 601.2h): the creature sacrificed to cast the
/// spell `permanent` was, and for a copy of that spell the one the original was cast by (CR 707.10). `None` if emerge was not paid.
fn sacrificed_for_emerge(q: &dyn Query, permanent: ObjectId) -> Option<ObjectId> {
    if !history::cast_by_own_way(q.card_table(), q.obj(permanent), WayKind::Emerge) {
        return None;
    }
    let (cast, _) = history::cast_paid_for(q, permanent)?;
    q.history().spell_cost_objects(cast.spell, CostOrigin::CastingWay, CostPart(0)).next()
}

/// "Create a 2/2 white Alien creature token. If this creature's emerge cost was paid, instead create X of those tokens, where X is
/// the sacrificed creature's toughness": as it last existed on the battlefield (CR 608.2h), and none for a toughness of 0 or less
/// (CR 107.1b).
fn create_aliens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = match sacrificed_for_emerge(g, item.object) {
        Some(creature) => g.chars(creature).toughness.unwrap_or(0).max(0) as u32,
        None => 1,
    };
    tokens::create(g, item.controller, &ALIEN, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{5}{W}"), filters::creature, "Emerge {5}{W}")],
    abilities: &[triggered(THIS_ENTERS, create_aliens, "When this creature enters, create a 2/2 white Alien creature token. If this creature's emerge cost was paid, instead create X of those tokens, where X is the sacrificed creature's toughness.")],
    ..oracle::ADIPOSE_OFFSPRING
};

pub static EXTRA: &[&CardDef] = &[&ALIEN];
