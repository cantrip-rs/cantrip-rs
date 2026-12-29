use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// A creature or a land (CR 205.2a): the object sacrificed as this spell's additional cost (CR 118.8).
fn creature_or_land(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) || chars.is(CardType::Land)
}

/// "Draw two cards." (CR 121.1)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    // As an additional cost to cast this spell, sacrifice a creature or land (CR 118.8, 601.2h): exactly one.
    additional_cost: Some(Cost::sacrifice(1, creature_or_land)),
    ..oracle::MERCILESS_RESOLVE
};
